//! The 3D view (chapter 09). It reads the game and writes color numbers into the 320x200 screen.
pub mod data;

use crate::data::*;
use crate::fixed::*;
use crate::game::types::*;
use crate::game::Game;
use crate::level::*;
use data::*;

const SCREENWIDTH: usize = 320;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
const MAXVISPLANES: usize = 128;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXOPENINGS: usize = SCREENWIDTH * 64;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const SIL_BOTH: i32 = 3;
const FUZZTABLE: [i32; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, -1, -1,
    -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];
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

#[derive(Clone)]
struct Visplane {
    height: Fixed,
    picnum: i32,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
    top: Vec<u8>,
    bottom: Vec<u8>,
}

#[derive(Clone, Copy)]
enum Clip {
    None,
    /// fixed array: -1 (negonearray) or viewheight (screenheightarray)
    Fixed(i16),
    /// index into openings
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
    maskedtexturecol: Clip,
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
    patch: usize,
    /// light table offset, or None for shadow
    colormap: Option<usize>,
    flags: i32,
}

pub struct Renderer {
    pub data: RenderData,
    // view size
    setblocks: i32,
    setdetail: bool,
    pub viewwidth: i32,
    pub scaledviewwidth: i32,
    pub viewheight: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    detailshift: i32,
    centerx: i32,
    centery: i32,
    centerxfrac: Fixed,
    centeryfrac: Fixed,
    projection: Fixed,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<Angle>,
    clipangle: Angle,
    yslope: Vec<Fixed>,
    distscale: Vec<Fixed>,
    scalelight: Vec<[usize; 48]>,
    zlight: Vec<[usize; 128]>,
    pspritescale: Fixed,
    pspriteiscale: Fixed,
    // frame
    viewx: Fixed,
    viewy: Fixed,
    viewz: Fixed,
    viewangle: Angle,
    viewsin: Fixed,
    viewcos: Fixed,
    extralight: i32,
    fixedcolormap: Option<usize>,
    sector_frame: Vec<u32>,
    frame: u32,
    solidsegs: Vec<(i32, i32)>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i16>,
    lastopening: usize,
    floorclip: Vec<i16>,
    ceilingclip: Vec<i16>,
    visplanes: Vec<Visplane>,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    spanstart: Vec<i32>,
    basexscale: Fixed,
    baseyscale: Fixed,
    vissprites: Vec<VisSprite>,
    spritelights: [usize; 48],
    fuzzpos: usize,
    // the current wall
    curline: usize,
    frontsector: usize,
    backsector: Option<usize>,
    rw_angle1: Angle,
    rw_normalangle: Angle,
    rw_distance: Fixed,
    // drawing state
    pub screen_base: usize,
}

struct SegState {
    rw_x: i32,
    rw_stopx: i32,
    segtextured: bool,
    markfloor: bool,
    markceiling: bool,
    maskedtexture: bool,
    toptexture: i32,
    bottomtexture: i32,
    midtexture: i32,
    rw_centerangle: Angle,
    rw_offset: Fixed,
    rw_scale: Fixed,
    rw_scalestep: Fixed,
    rw_midtexturemid: Fixed,
    rw_toptexturemid: Fixed,
    rw_bottomtexturemid: Fixed,
    pixhigh: Fixed,
    pixlow: Fixed,
    pixhighstep: Fixed,
    pixlowstep: Fixed,
    topfrac: Fixed,
    topstep: Fixed,
    bottomfrac: Fixed,
    bottomstep: Fixed,
    walllights: [usize; 48],
    maskedcol: isize,
}

fn point_to_dist(viewx: Fixed, viewy: Fixed, x: Fixed, y: Fixed) -> Fixed {
    let mut dx = x.wrapping_sub(viewx).wrapping_abs();
    let mut dy = y.wrapping_sub(viewy).wrapping_abs();
    if dy > dx {
        std::mem::swap(&mut dx, &mut dy);
    }
    let idx = ((fixed_div(dy, dx) as u32) >> 5).min(2048) as usize;
    let angle = TANTOANGLE[idx].wrapping_add(ANG90) >> 19;
    fixed_div(dx, finesine(angle as usize))
}

impl Renderer {
    pub fn new(g: &Game) -> Renderer {
        let data = RenderData::new(&g.wad, &g.gfx);
        let mut r = Renderer {
            data,
            setblocks: -1,
            setdetail: false,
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
            xtoviewangle: vec![0; 321],
            clipangle: 0,
            yslope: vec![0; 200],
            distscale: vec![0; 320],
            scalelight: vec![[0; 48]; 16],
            zlight: vec![[0; 128]; 16],
            pspritescale: 0,
            pspriteiscale: 0,
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcolormap: None,
            sector_frame: Vec::new(),
            frame: 0,
            solidsegs: vec![(0, 0); 64],
            newend: 0,
            drawsegs: Vec::new(),
            openings: vec![0; MAXOPENINGS + 640],
            lastopening: 0,
            floorclip: vec![0; 320],
            ceilingclip: vec![0; 320],
            visplanes: Vec::new(),
            floorplane: None,
            ceilingplane: None,
            spanstart: vec![0; 200],
            basexscale: 0,
            baseyscale: 0,
            vissprites: Vec::new(),
            spritelights: [0; 48],
            fuzzpos: 0,
            curline: 0,
            frontsector: 0,
            backsector: None,
            rw_angle1: 0,
            rw_normalangle: 0,
            rw_distance: 0,
            screen_base: 0,
        };
        // zlight (§4)
        for i in 0..16 {
            let startmap = ((15 - i) * 2) * 32 / 16;
            for j in 0..128 {
                let scale = fixed_div(160 * FRACUNIT, ((j + 1) << 20) as i32) >> 12;
                let level = (startmap - scale / 2).clamp(0, 31);
                r.zlight[i as usize][j as usize] = level as usize * 256;
            }
        }
        r
    }

    /// R_ExecuteSetViewSize (§2)
    pub fn set_view_size(&mut self, blocks: i32, low: bool) {
        if blocks == self.setblocks && low == self.setdetail {
            return;
        }
        self.setblocks = blocks;
        self.setdetail = low;
        if blocks == 11 {
            self.scaledviewwidth = 320;
            self.viewheight = 200;
        } else {
            self.scaledviewwidth = blocks * 32;
            self.viewheight = (blocks * 168 / 10) & !7;
        }
        self.detailshift = low as i32;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        self.viewwindowx = (320 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == 320 { 0 } else { (200 - 32 - self.viewheight) >> 1 };
        // texture mapping (§3.1)
        let focallength = fixed_div(self.centerxfrac, finetangent(3072));
        for i in 0..4096 {
            let ft = finetangent(i);
            let t = if ft > FRACUNIT * 2 {
                -1
            } else if ft < -FRACUNIT * 2 {
                self.viewwidth + 1
            } else {
                let t = fixed_mul(ft, focallength);
                let t = (self.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> 16;
                t.clamp(-1, self.viewwidth + 1)
            };
            self.viewangletox[i] = t;
        }
        for x in 0..=self.viewwidth {
            let mut i = 0;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << 19).wrapping_sub(ANG90);
        }
        for i in 0..4096 {
            if self.viewangletox[i] == -1 {
                self.viewangletox[i] = 0;
            } else if self.viewangletox[i] == self.viewwidth + 1 {
                self.viewangletox[i] = self.viewwidth;
            }
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * self.viewwidth / 320;
        self.pspriteiscale = FRACUNIT * 320 / self.viewwidth;
        for i in 0..self.viewheight {
            let dy = (((i - self.viewheight / 2) << 16) + FRACUNIT / 2).abs();
            self.yslope[i as usize] = fixed_div((self.viewwidth << self.detailshift) / 2 * FRACUNIT, dy);
        }
        for i in 0..self.viewwidth {
            let cosadj = finecosine((self.xtoviewangle[i as usize] >> 19) as usize).abs();
            self.distscale[i as usize] = fixed_div(FRACUNIT, cosadj);
        }
        for i in 0..16i32 {
            let startmap = ((15 - i) * 2) * 32 / 16;
            for j in 0..48i32 {
                let level = (startmap - j * 320 / (self.viewwidth << self.detailshift) / 2).clamp(0, 31);
                self.scalelight[i as usize][j as usize] = level as usize * 256;
            }
        }
    }

    // ---------- the frame ----------

    pub fn render_player_view(&mut self, g: &mut Game, screen: &mut [u8]) {
        let p = &g.players[g.displayplayer];
        let mo = &g.mobjs[p.mo as usize];
        self.viewx = mo.x;
        self.viewy = mo.y;
        self.viewangle = mo.angle;
        self.extralight = p.extralight;
        self.viewz = p.viewz;
        self.viewsin = finesine((self.viewangle >> 19) as usize);
        self.viewcos = finecosine((self.viewangle >> 19) as usize);
        self.fixedcolormap = if p.fixedcolormap != 0 { Some(p.fixedcolormap as usize * 256) } else { None };
        self.frame = self.frame.wrapping_add(1);
        if self.sector_frame.len() != g.level.sectors.len() {
            self.sector_frame = vec![0; g.level.sectors.len()];
        }
        // clear
        self.solidsegs[0] = (-0x7fffffff, -1);
        self.solidsegs[1] = (self.viewwidth, 0x7fffffff);
        self.newend = 2;
        self.drawsegs.clear();
        for i in 0..self.viewwidth as usize {
            self.floorclip[i] = self.viewheight as i16;
            self.ceilingclip[i] = -1;
        }
        self.visplanes.clear();
        self.lastopening = 0;
        let angle = (self.viewangle.wrapping_sub(ANG90) >> 19) as usize;
        self.basexscale = fixed_div(finecosine(angle), self.centerxfrac);
        self.baseyscale = fixed_div(finesine(angle), self.centerxfrac).wrapping_neg();
        self.vissprites.clear();
        let nn = g.level.nodes.len();
        if nn == 0 {
            self.subsector(g, screen, 0);
        } else {
            self.render_bsp_node(g, screen, (nn - 1) as u16);
        }
        if self.lastopening > MAXOPENINGS {
            crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.lastopening));
        }
        self.draw_planes(g, screen);
        self.draw_masked(g, screen);
        self.draw_player_sprites(g, screen);
    }

    fn render_bsp_node(&mut self, g: &mut Game, screen: &mut [u8], bspnum: u16) {
        if bspnum & NF_SUBSECTOR != 0 {
            if bspnum == 0xffff {
                self.subsector(g, screen, 0);
            } else {
                self.subsector(g, screen, (bspnum & !NF_SUBSECTOR) as usize);
            }
            return;
        }
        let bsp = g.level.nodes[bspnum as usize];
        let side = Level::point_on_node_side(self.viewx, self.viewy, &bsp);
        self.render_bsp_node(g, screen, bsp.children[side]);
        if self.check_bbox(&bsp.bbox[side ^ 1]) {
            self.render_bsp_node(g, screen, bsp.children[side ^ 1]);
        }
    }

    fn check_bbox(&self, b: &[Fixed; 4]) -> bool {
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
        let c = CHECKCOORD[boxpos];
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
        let a1 = (angle1.wrapping_add(ANG90) >> 19) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> 19) as usize;
        let sx1 = self.viewangletox[a1];
        let mut sx2 = self.viewangletox[a2];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut s = 0;
        while self.solidsegs[s].1 < sx2 {
            s += 1;
        }
        !(sx1 >= self.solidsegs[s].0 && sx2 <= self.solidsegs[s].1)
    }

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
        self.new_plane(height, picnum, lightlevel, 320, -1)
    }

    fn new_plane(&mut self, height: Fixed, picnum: i32, lightlevel: i32, minx: i32, maxx: i32) -> usize {
        if self.visplanes.len() == MAXVISPLANES {
            crate::fatal("R_FindPlane: no more visplanes");
        }
        self.visplanes.push(Visplane { height, picnum, lightlevel, minx, maxx, top: vec![0xff; 322], bottom: vec![0; 322] });
        self.visplanes.len() - 1
    }

    fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &self.visplanes[pl];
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
            let p = &mut self.visplanes[pl];
            p.minx = unionl;
            p.maxx = unionh;
            return pl;
        }
        let (h, pic, l) = (p.height, p.picnum, p.lightlevel);
        self.new_plane(h, pic, l, start, stop)
    }

    fn subsector(&mut self, g: &mut Game, screen: &mut [u8], num: usize) {
        if num >= g.level.subsectors.len() {
            crate::fatal(&format!("R_Subsector: ss {} with numss = {}", num, g.level.subsectors.len()));
        }
        let sub = g.level.subsectors[num];
        let fs = sub.sector;
        self.frontsector = fs;
        let sec = &g.level.sectors[fs];
        let sky = g.gfx.skyflatnum;
        self.floorplane =
            if sec.floorheight < self.viewz { Some(self.find_plane(sec.floorheight, sec.floorpic, sec.lightlevel, sky)) } else { None };
        let sec = &g.level.sectors[fs];
        self.ceilingplane = if sec.ceilingheight > self.viewz || sec.ceilingpic == sky {
            Some(self.find_plane(sec.ceilingheight, sec.ceilingpic, sec.lightlevel, sky))
        } else {
            None
        };
        self.add_sprites(g, fs);
        for i in 0..sub.numlines {
            self.add_line(g, screen, sub.firstline + i);
        }
        if self.newend > 32 {
            crate::fatal("R_Subsector: solidsegs overflow");
        }
    }

    fn add_line(&mut self, g: &mut Game, screen: &mut [u8], segi: usize) {
        self.curline = segi;
        let seg = g.level.segs[segi];
        let v1 = g.level.vertexes[seg.v1];
        let v2 = g.level.vertexes[seg.v2];
        let mut angle1 = point_to_angle2(self.viewx, self.viewy, v1.x, v1.y);
        let mut angle2 = point_to_angle2(self.viewx, self.viewy, v2.x, v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        self.rw_angle1 = angle1;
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
        let x1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> 19) as usize];
        let x2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> 19) as usize];
        if x1 == x2 {
            return;
        }
        self.backsector = seg.backsector;
        let front = &g.level.sectors[self.frontsector];
        let Some(bs) = seg.backsector else {
            self.clip_solid(g, screen, x1, x2 - 1);
            return;
        };
        let back = &g.level.sectors[bs];
        if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
            self.clip_solid(g, screen, x1, x2 - 1);
            return;
        }
        if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
            self.clip_pass(g, screen, x1, x2 - 1);
            return;
        }
        if back.ceilingpic == front.ceilingpic
            && back.floorpic == front.floorpic
            && back.lightlevel == front.lightlevel
            && g.level.sides[seg.sidedef].midtexture == 0
        {
            return;
        }
        self.clip_pass(g, screen, x1, x2 - 1);
    }

    fn clip_solid(&mut self, g: &mut Game, screen: &mut [u8], first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, screen, first, last);
                let mut next = self.newend;
                self.newend += 1;
                if self.newend >= self.solidsegs.len() {
                    self.solidsegs.resize(self.newend + 8, (0, 0));
                }
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next] = (first, last);
                return;
            }
            let f = self.solidsegs[start].0;
            self.store_wall_range(g, screen, first, f - 1);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            let (a, b) = (self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
            self.store_wall_range(g, screen, a, b);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.solidsegs[next].1 + 1;
            self.store_wall_range(g, screen, a, last);
            self.solidsegs[start].1 = last;
        }
        // crunch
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
            if next >= self.solidsegs.len() {
                self.solidsegs.resize(next + 8, (0, 0));
            }
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }

    fn clip_pass(&mut self, g: &mut Game, screen: &mut [u8], first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, screen, first, last);
                return;
            }
            let f = self.solidsegs[start].0;
            self.store_wall_range(g, screen, first, f - 1);
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        while last >= self.solidsegs[start + 1].0 - 1 {
            let (a, b) = (self.solidsegs[start].1 + 1, self.solidsegs[start + 1].0 - 1);
            self.store_wall_range(g, screen, a, b);
            start += 1;
            if last <= self.solidsegs[start].1 {
                return;
            }
        }
        let a = self.solidsegs[start].1 + 1;
        self.store_wall_range(g, screen, a, last);
    }

    fn scale_from_global_angle(&self, visangle: Angle) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(self.rw_normalangle));
        let sinea = finesine((anglea >> 19) as usize);
        let sineb = finesine((angleb >> 19) as usize);
        let num = fixed_mul(self.projection, sineb) << self.detailshift;
        let den = fixed_mul(self.rw_distance, sinea);
        if den > num >> 16 {
            let s = fixed_div(num, den);
            s.clamp(256, 64 * FRACUNIT)
        } else {
            64 * FRACUNIT
        }
    }

    fn wall_lights(&self, g: &Game, sector: usize, seg: &Seg) -> [usize; 48] {
        let mut lightnum = (g.level.sectors[sector].lightlevel >> 4) + self.extralight;
        let v1 = g.level.vertexes[seg.v1];
        let v2 = g.level.vertexes[seg.v2];
        if v1.y == v2.y {
            lightnum -= 1;
        } else if v1.x == v2.x {
            lightnum += 1;
        }
        self.scalelight[lightnum.clamp(0, 15) as usize]
    }

    fn store_wall_range(&mut self, g: &mut Game, screen: &mut [u8], start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let seg = g.level.segs[self.curline];
        let sidedef = g.level.sides[seg.sidedef];
        let linedef = g.level.lines[seg.linedef];
        g.level.lines[seg.linedef].flags |= ML_MAPPED;
        self.rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (self.rw_normalangle.wrapping_sub(self.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let v1 = g.level.vertexes[seg.v1];
        let hyp = point_to_dist(self.viewx, self.viewy, v1.x, v1.y);
        let sineval = finesine((distangle >> 19) as usize);
        self.rw_distance = fixed_mul(hyp, sineval);
        let mut ds = DrawSeg {
            curline: self.curline,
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
            maskedtexturecol: Clip::None,
        };
        let mut st = SegState {
            rw_x: start,
            rw_stopx: stop + 1,
            segtextured: false,
            markfloor: false,
            markceiling: false,
            maskedtexture: false,
            toptexture: 0,
            bottomtexture: 0,
            midtexture: 0,
            rw_centerangle: 0,
            rw_offset: 0,
            rw_scale: 0,
            rw_scalestep: 0,
            rw_midtexturemid: 0,
            rw_toptexturemid: 0,
            rw_bottomtexturemid: 0,
            pixhigh: 0,
            pixlow: 0,
            pixhighstep: 0,
            pixlowstep: 0,
            topfrac: 0,
            topstep: 0,
            bottomfrac: 0,
            bottomstep: 0,
            walllights: [0; 48],
            maskedcol: 0,
        };
        st.rw_scale = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]));
        ds.scale1 = st.rw_scale;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]));
            st.rw_scalestep = (ds.scale2.wrapping_sub(st.rw_scale)) / (stop - start);
            ds.scalestep = st.rw_scalestep;
        } else {
            ds.scale2 = ds.scale1;
        }
        let front = g.level.sectors[self.frontsector].clone();
        let sky = g.gfx.skyflatnum;
        let mut worldtop = front.ceilingheight.wrapping_sub(self.viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(self.viewz);
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let texh = |t: i32| -> Fixed { self.data.textures.get(t as usize).map(|x| x.height).unwrap_or(0) << 16 };
        match self.backsector {
            None => {
                st.midtexture = g.texturetranslation[sidedef.midtexture as usize];
                st.markfloor = true;
                st.markceiling = true;
                if linedef.flags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = front.floorheight.wrapping_add(texh(sidedef.midtexture));
                    st.rw_midtexturemid = vtop.wrapping_sub(self.viewz);
                } else {
                    st.rw_midtexturemid = worldtop;
                }
                st.rw_midtexturemid = st.rw_midtexturemid.wrapping_add(sidedef.rowoffset);
                ds.silhouette = SIL_BOTH;
                ds.sprtopclip = Clip::Fixed(self.viewheight as i16);
                ds.sprbottomclip = Clip::Fixed(-1);
                ds.bsilheight = MAXINT;
                ds.tsilheight = MININT;
            }
            Some(bsi) => {
                let back = g.level.sectors[bsi].clone();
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
                    ds.sprbottomclip = Clip::Fixed(-1);
                    ds.bsilheight = MAXINT;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if back.floorheight >= front.ceilingheight {
                    ds.sprtopclip = Clip::Fixed(self.viewheight as i16);
                    ds.tsilheight = MININT;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = back.ceilingheight.wrapping_sub(self.viewz);
                worldlow = back.floorheight.wrapping_sub(self.viewz);
                if front.ceilingpic == sky && back.ceilingpic == sky {
                    worldtop = worldhigh;
                }
                st.markfloor = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
                st.markceiling = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    st.markceiling = true;
                    st.markfloor = true;
                }
                if worldhigh < worldtop {
                    st.toptexture = g.texturetranslation[sidedef.toptexture as usize];
                    if linedef.flags & ML_DONTPEGTOP != 0 {
                        st.rw_toptexturemid = worldtop;
                    } else {
                        let vtop = back.ceilingheight.wrapping_add(texh(sidedef.toptexture));
                        st.rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                    }
                }
                if worldlow > worldbottom {
                    st.bottomtexture = g.texturetranslation[sidedef.bottomtexture as usize];
                    if linedef.flags & ML_DONTPEGBOTTOM != 0 {
                        st.rw_bottomtexturemid = worldtop;
                    } else {
                        st.rw_bottomtexturemid = worldlow;
                    }
                }
                st.rw_toptexturemid = st.rw_toptexturemid.wrapping_add(sidedef.rowoffset);
                st.rw_bottomtexturemid = st.rw_bottomtexturemid.wrapping_add(sidedef.rowoffset);
                if sidedef.midtexture != 0 {
                    st.maskedtexture = true;
                    let base = self.lastopening as isize - start as isize;
                    st.maskedcol = base;
                    ds.maskedtexturecol = Clip::Open(base);
                    self.lastopening += (st.rw_stopx - start) as usize;
                    if self.lastopening > self.openings.len() {
                        crate::fatal("R_StoreWallRange: opening overflow");
                    }
                }
            }
        }
        st.segtextured = st.midtexture != 0 || st.toptexture != 0 || st.bottomtexture != 0 || st.maskedtexture;
        if st.segtextured {
            let mut offsetangle = self.rw_normalangle.wrapping_sub(self.rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = finesine((offsetangle >> 19) as usize);
            st.rw_offset = fixed_mul(hyp, sineval);
            if self.rw_normalangle.wrapping_sub(self.rw_angle1) < ANG180 {
                st.rw_offset = st.rw_offset.wrapping_neg();
            }
            st.rw_offset = st.rw_offset.wrapping_add(sidedef.textureoffset).wrapping_add(seg.offset);
            st.rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(self.rw_normalangle);
            if self.fixedcolormap.is_none() {
                st.walllights = self.wall_lights(g, self.frontsector, &seg);
            }
        }
        if front.floorheight >= self.viewz {
            st.markfloor = false;
        }
        if front.ceilingheight <= self.viewz && front.ceilingpic != sky {
            st.markceiling = false;
        }
        worldtop >>= 4;
        worldbottom >>= 4;
        st.topstep = fixed_mul(st.rw_scalestep, worldtop).wrapping_neg();
        st.topfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldtop, st.rw_scale));
        st.bottomstep = fixed_mul(st.rw_scalestep, worldbottom).wrapping_neg();
        st.bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldbottom, st.rw_scale));
        if self.backsector.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                st.pixhigh = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldhigh, st.rw_scale));
                st.pixhighstep = fixed_mul(st.rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                st.pixlow = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldlow, st.rw_scale));
                st.pixlowstep = fixed_mul(st.rw_scalestep, worldlow).wrapping_neg();
            }
        }
        if st.markceiling {
            if let Some(cp) = self.ceilingplane {
                self.ceilingplane = Some(self.check_plane(cp, st.rw_x, st.rw_stopx - 1));
            }
        }
        if st.markfloor {
            if let Some(fp) = self.floorplane {
                self.floorplane = Some(self.check_plane(fp, st.rw_x, st.rw_stopx - 1));
            }
        }
        self.render_seg_loop(g, screen, &mut st);
        // save sprite clipping info
        let n = (st.rw_stopx - start) as usize;
        if (ds.silhouette & SIL_TOP != 0 || st.maskedtexture) && matches!(ds.sprtopclip, Clip::None) {
            let base = self.lastopening;
            for k in 0..n {
                self.openings[base + k] = self.ceilingclip[start as usize + k];
            }
            ds.sprtopclip = Clip::Open(base as isize - start as isize);
            self.lastopening += n;
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || st.maskedtexture) && matches!(ds.sprbottomclip, Clip::None) {
            let base = self.lastopening;
            if base + n > self.openings.len() {
                crate::fatal("R_StoreWallRange: opening overflow");
            }
            for k in 0..n {
                self.openings[base + k] = self.floorclip[start as usize + k];
            }
            ds.sprbottomclip = Clip::Open(base as isize - start as isize);
            self.lastopening += n;
        }
        if st.maskedtexture && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = MININT;
        }
        if st.maskedtexture && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = MAXINT;
        }
        self.drawsegs.push(ds);
    }

    fn render_seg_loop(&mut self, g: &Game, screen: &mut [u8], st: &mut SegState) {
        while st.rw_x < st.rw_stopx {
            let x = st.rw_x as usize;
            let mut yl = (st.topfrac.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
            if yl < self.ceilingclip[x] as i32 + 1 {
                yl = self.ceilingclip[x] as i32 + 1;
            }
            if st.markceiling {
                let top = self.ceilingclip[x] as i32 + 1;
                let mut bottom = yl - 1;
                if bottom >= self.floorclip[x] as i32 {
                    bottom = self.floorclip[x] as i32 - 1;
                }
                if top <= bottom {
                    if let Some(cp) = self.ceilingplane {
                        self.visplanes[cp].top[x + 1] = top as u8;
                        self.visplanes[cp].bottom[x + 1] = bottom as u8;
                    }
                }
            }
            let mut yh = st.bottomfrac >> HEIGHTBITS;
            if yh >= self.floorclip[x] as i32 {
                yh = self.floorclip[x] as i32 - 1;
            }
            if st.markfloor {
                let mut top = yh + 1;
                let bottom = self.floorclip[x] as i32 - 1;
                if top <= self.ceilingclip[x] as i32 {
                    top = self.ceilingclip[x] as i32 + 1;
                }
                if top <= bottom {
                    if let Some(fp) = self.floorplane {
                        self.visplanes[fp].top[x + 1] = top as u8;
                        self.visplanes[fp].bottom[x + 1] = bottom as u8;
                    }
                }
            }
            let mut texturecolumn = 0;
            let mut colormap = 0;
            let mut iscale = 0u32;
            if st.segtextured {
                let angle = (st.rw_centerangle.wrapping_add(self.xtoviewangle[x]) >> 19) as usize;
                texturecolumn = st.rw_offset.wrapping_sub(fixed_mul(finetangent(angle), self.rw_distance)) >> 16;
                let index = ((st.rw_scale as u32) >> 12).min(47) as usize;
                colormap = self.fixedcolormap.unwrap_or(st.walllights[index]);
                iscale = 0xffff_ffffu32 / (st.rw_scale as u32).max(1);
            }
            if st.midtexture != 0 {
                self.draw_wall_column(screen, x as i32, yl, yh, st.rw_midtexturemid, st.midtexture, texturecolumn, colormap, iscale);
                self.ceilingclip[x] = self.viewheight as i16;
                self.floorclip[x] = -1;
            } else {
                if st.toptexture != 0 {
                    let mut mid = st.pixhigh >> HEIGHTBITS;
                    st.pixhigh = st.pixhigh.wrapping_add(st.pixhighstep);
                    if mid >= self.floorclip[x] as i32 {
                        mid = self.floorclip[x] as i32 - 1;
                    }
                    if mid >= yl {
                        self.draw_wall_column(screen, x as i32, yl, mid, st.rw_toptexturemid, st.toptexture, texturecolumn, colormap, iscale);
                        self.ceilingclip[x] = mid as i16;
                    } else {
                        self.ceilingclip[x] = (yl - 1) as i16;
                    }
                } else if st.markceiling {
                    self.ceilingclip[x] = (yl - 1) as i16;
                }
                if st.bottomtexture != 0 {
                    let mut mid = (st.pixlow.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
                    st.pixlow = st.pixlow.wrapping_add(st.pixlowstep);
                    if mid <= self.ceilingclip[x] as i32 {
                        mid = self.ceilingclip[x] as i32 + 1;
                    }
                    if mid <= yh {
                        self.draw_wall_column(screen, x as i32, mid, yh, st.rw_bottomtexturemid, st.bottomtexture, texturecolumn, colormap, iscale);
                        self.floorclip[x] = mid as i16;
                    } else {
                        self.floorclip[x] = (yh + 1) as i16;
                    }
                } else if st.markfloor {
                    self.floorclip[x] = (yh + 1) as i16;
                }
                if st.maskedtexture {
                    self.openings[(st.maskedcol + x as isize) as usize] = texturecolumn as i16;
                }
            }
            st.rw_scale = st.rw_scale.wrapping_add(st.rw_scalestep);
            st.topfrac = st.topfrac.wrapping_add(st.topstep);
            st.bottomfrac = st.bottomfrac.wrapping_add(st.bottomstep);
            st.rw_x += 1;
        }
        let _ = g;
    }

    #[inline]
    fn put(&self, screen: &mut [u8], x: i32, y: i32, c: u8) {
        let sx = self.viewwindowx + (x << self.detailshift);
        let o = ((self.viewwindowy + y) as usize) * SCREENWIDTH + sx as usize;
        screen[o] = c;
        if self.detailshift == 1 {
            screen[o + 1] = c;
        }
    }

    fn check_column_range(&self, yl: i32, yh: i32) {
        if yl < 0 || yh >= self.viewheight {
            crate::fatal(&format!("R_DrawColumn: {} to {} out of the view", yl, yh));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_wall_column(&self, screen: &mut [u8], x: i32, yl: i32, yh: i32, texturemid: Fixed, tex: i32, col: i32, colormap: usize, iscale: u32) {
        if yh < yl {
            return;
        }
        self.check_column_range(yl, yh);
        let t = &self.data.textures[tex as usize];
        let mem = &t.columns[(col & t.widthmask) as usize];
        let step = iscale as i32;
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(step));
        let cm = &self.data.colormaps[colormap..colormap + 256];
        for y in yl..=yh {
            let c = cm[mem.at(((frac >> 16) & 127) as isize) as usize];
            self.put(screen, x, y, c);
            frac = frac.wrapping_add(step);
        }
    }

    // ---------- floors and ceilings (§6) ----------

    fn draw_planes(&mut self, g: &Game, screen: &mut [u8]) {
        let sky = g.gfx.skyflatnum;
        for pi in 0..self.visplanes.len() {
            if self.visplanes[pi].minx > self.visplanes[pi].maxx {
                continue;
            }
            let pl = self.visplanes[pi].clone();
            if pl.picnum == sky {
                let iscale = self.pspriteiscale >> self.detailshift;
                let t = &self.data.textures[g.texturetranslation[g.skytexture as usize] as usize];
                for x in pl.minx..=pl.maxx {
                    let yl = pl.top[(x + 1) as usize] as i32;
                    let yh = pl.bottom[(x + 1) as usize] as i32;
                    if yl <= yh && pl.top[(x + 1) as usize] != 0xff {
                        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22) as i32;
                        self.check_column_range(yl, yh);
                        let mem = &t.columns[(angle & t.widthmask) as usize];
                        let mut frac = (100 * FRACUNIT).wrapping_add((yl - self.centery).wrapping_mul(iscale));
                        for y in yl..=yh {
                            let c = self.data.colormaps[mem.at(((frac >> 16) & 127) as isize) as usize];
                            self.put(screen, x, y, c);
                            frac = frac.wrapping_add(iscale);
                        }
                    }
                }
                continue;
            }
            let flat = self.data.flats[g.flattranslation[pl.picnum as usize] as usize].clone();
            let planeheight = pl.height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((pl.lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
            let mut top = pl.top.clone();
            let bottom = &pl.bottom;
            top[(pl.maxx + 2) as usize] = 0xff;
            top[pl.minx as usize] = 0xff;
            let stop = pl.maxx + 1;
            for x in pl.minx..=stop {
                let (mut t1, mut b1) = (top[x as usize] as i32, bottom[x as usize] as i32);
                let (mut t2, mut b2) = (top[(x + 1) as usize] as i32, bottom[(x + 1) as usize] as i32);
                if t1 == 0xff {
                    b1 = -1;
                }
                if t2 == 0xff {
                    b2 = -1;
                }
                while t1 < t2 && t1 <= b1 {
                    self.map_plane(screen, t1, self.spanstart[t1 as usize], x - 1, planeheight, &flat, light);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    self.map_plane(screen, b1, self.spanstart[b1 as usize], x - 1, planeheight, &flat, light);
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
    fn map_plane(&self, screen: &mut [u8], y: i32, x1: i32, x2: i32, planeheight: Fixed, flat: &[u8], light: usize) {
        if x2 < x1 || x1 < 0 || x2 >= self.viewwidth || y < 0 || y >= self.viewheight {
            if x2 >= x1 {
                crate::fatal(&format!("R_MapPlane: {}, {} at {}", x1, x2, y));
            }
            return;
        }
        let distance = fixed_mul(planeheight, self.yslope[y as usize]);
        let xstep = fixed_mul(distance, self.basexscale);
        let ystep = fixed_mul(distance, self.baseyscale);
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]) >> 19) as usize;
        let xfrac = self.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let colormap = match self.fixedcolormap {
            Some(f) => f,
            None => self.zlight[light][((distance as u32) >> 20).min(127) as usize],
        };
        let pack = |a: Fixed, b: Fixed| -> u32 { (((a >> 6) as u32 & 0xffff) << 16) | ((b >> 6) as u32 & 0xffff) };
        let mut pos = pack(xfrac, yfrac);
        let step = pack(xstep, ystep);
        let cm = &self.data.colormaps[colormap..colormap + 256];
        for x in x1..=x2 {
            let spot = ((pos >> 26) | ((pos >> 4) & 0x0fc0)) as usize;
            self.put(screen, x, y, cm[flat[spot] as usize]);
            pos = pos.wrapping_add(step);
        }
    }

    // ---------- objects (§8, §9) ----------

    fn add_sprites(&mut self, g: &Game, sec: usize) {
        if self.sector_frame[sec] == self.frame {
            return;
        }
        self.sector_frame[sec] = self.frame;
        let lightnum = ((g.level.sectors[sec].lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
        self.spritelights = self.scalelight[lightnum];
        let mut t = g.level.sectors[sec].thinglist;
        while t != NOMOBJ {
            self.project_sprite(g, t);
            t = g.mobjs[t as usize].snext;
        }
    }

    fn project_sprite(&mut self, g: &Game, id: MobjId) {
        let thing = &g.mobjs[id as usize];
        let tr_x = thing.x.wrapping_sub(self.viewx);
        let tr_y = thing.y.wrapping_sub(self.viewy);
        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < 4 * FRACUNIT {
            return;
        }
        let xscale = fixed_div(self.projection, tz);
        let gxt = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, self.viewcos);
        let mut tx = (gyt.wrapping_add(gxt)).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        let spr = thing.sprite as usize;
        let frame = (thing.frame & 0x7fff) as usize;
        let Some(sprframe) = self.data.sprites.get(spr).and_then(|f| f.get(frame)).copied() else {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", spr, frame));
        };
        let (lump, flip) = if sprframe.rotate {
            let ang = point_to_angle2(self.viewx, self.viewy, thing.x, thing.y);
            let rot = (ang.wrapping_sub(thing.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sprframe.lump[rot], sprframe.flip[rot])
        } else {
            (sprframe.lump[0], sprframe.flip[0])
        };
        let info = &self.data.sprite_lumps[lump as usize].0;
        tx = tx.wrapping_sub(info.leftoffset << 16);
        let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> 16;
        if x1 > self.viewwidth {
            return;
        }
        tx = tx.wrapping_add(info.width << 16);
        let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> 16) - 1;
        if x2 < 0 {
            return;
        }
        if self.vissprites.len() == MAXVISSPRITES {
            return;
        }
        let gzt = thing.z.wrapping_add(info.topoffset << 16);
        let iscale = fixed_div(FRACUNIT, xscale);
        let mut vis = VisSprite {
            x1: x1.max(0),
            x2: x2.min(self.viewwidth - 1),
            gx: thing.x,
            gy: thing.y,
            gz: thing.z,
            gzt,
            startfrac: 0,
            scale: xscale << self.detailshift,
            xiscale: iscale,
            texturemid: gzt.wrapping_sub(self.viewz),
            patch: lump as usize,
            colormap: None,
            flags: thing.flags,
        };
        if flip {
            vis.startfrac = (info.width << 16) - 1;
            vis.xiscale = iscale.wrapping_neg();
        }
        if vis.x1 > x1 {
            vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
        }
        vis.colormap = if thing.flags & MF_SHADOWED != 0 {
            None
        } else if let Some(f) = self.fixedcolormap {
            Some(f)
        } else if thing.frame & 0x8000 != 0 {
            Some(0)
        } else {
            let index = ((xscale >> (12 - self.detailshift)) as u32).min(47) as usize;
            Some(self.spritelights[index])
        };
        self.vissprites.push(vis);
    }

    fn clip_value(&self, c: Clip, x: i32) -> i16 {
        match c {
            Clip::None => 0,
            Clip::Fixed(v) => v,
            Clip::Open(b) => self.openings[(b + x as isize) as usize],
        }
    }

    fn draw_masked(&mut self, g: &Game, screen: &mut [u8]) {
        let mut order: Vec<usize> = (0..self.vissprites.len()).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        for i in order {
            let spr = self.vissprites[i];
            self.draw_sprite(g, screen, &spr);
        }
        for d in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[d];
            if !matches!(ds.maskedtexturecol, Clip::None) {
                self.render_masked_seg_range(g, screen, &ds, ds.x1, ds.x2);
            }
        }
    }

    fn draw_sprite(&mut self, g: &Game, screen: &mut [u8], spr: &VisSprite) {
        let mut clipbot = [-2i16; 320];
        let mut cliptop = [-2i16; 320];
        for d in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[d];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && matches!(ds.maskedtexturecol, Clip::None)) {
                continue;
            }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            let seg = g.level.segs[ds.curline];
            if scale < spr.scale || (lowscale < spr.scale && self.point_on_seg_side(g, spr.gx, spr.gy, &seg) == 0) {
                if !matches!(ds.maskedtexturecol, Clip::None) {
                    self.render_masked_seg_range(g, screen, &ds, r1, r2);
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
                if sil & SIL_BOTTOM != 0 && clipbot[x as usize] == -2 {
                    clipbot[x as usize] = self.clip_value(ds.sprbottomclip, x);
                }
                if sil & SIL_TOP != 0 && cliptop[x as usize] == -2 {
                    cliptop[x as usize] = self.clip_value(ds.sprtopclip, x);
                }
            }
        }
        for x in spr.x1..=spr.x2 {
            if clipbot[x as usize] == -2 {
                clipbot[x as usize] = self.viewheight as i16;
            }
            if cliptop[x as usize] == -2 {
                cliptop[x as usize] = -1;
            }
        }
        self.draw_vis_sprite(g, screen, spr, &cliptop, &clipbot);
    }

    fn point_on_seg_side(&self, g: &Game, x: Fixed, y: Fixed, seg: &Seg) -> i32 {
        let v1 = g.level.vertexes[seg.v1];
        let v2 = g.level.vertexes[seg.v2];
        let lx = v1.x;
        let ly = v1.y;
        let ldx = v2.x.wrapping_sub(lx);
        let ldy = v2.y.wrapping_sub(ly);
        if ldx == 0 {
            if x <= lx {
                return (ldy > 0) as i32;
            }
            return (ldy < 0) as i32;
        }
        if ldy == 0 {
            if y <= ly {
                return (ldx < 0) as i32;
            }
            return (ldx > 0) as i32;
        }
        let dx = x.wrapping_sub(lx);
        let dy = y.wrapping_sub(ly);
        if (ldy ^ ldx ^ dx ^ dy) as u32 & 0x8000_0000 != 0 {
            if (ldy ^ dx) as u32 & 0x8000_0000 != 0 {
                return 1;
            }
            return 0;
        }
        let left = fixed_mul(ldy >> 16, dx);
        let right = fixed_mul(dy, ldx >> 16);
        if right < left {
            0
        } else {
            1
        }
    }

    fn draw_vis_sprite(&mut self, g: &Game, screen: &mut [u8], vis: &VisSprite, cliptop: &[i16; 320], clipbot: &[i16; 320]) {
        let lumpnum = self.data.sprite_lumps[vis.patch].1;
        let l = &g.wad.lumps[lumpnum];
        let base = Mem { data: l.data.clone(), pos: l.offset as isize };
        let width = self.data.sprite_lumps[vis.patch].0.width;
        let iscale = vis.xiscale.wrapping_abs() >> self.detailshift;
        let mut frac = vis.startfrac;
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(vis.texturemid, spryscale));
        let trans = ((vis.flags as u32 >> 26) & 3) as usize;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> 16;
            if texturecolumn < 0 || texturecolumn >= width {
                crate::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let o = 8 + 4 * texturecolumn as isize;
            let ofs = u32::from_le_bytes([base.at(o), base.at(o + 1), base.at(o + 2), base.at(o + 3)]) as isize;
            let col = Mem { data: base.data.clone(), pos: base.pos + ofs };
            self.draw_masked_column(screen, x, &col, sprtopscreen, spryscale, vis.texturemid, iscale, vis.colormap, trans, cliptop[x as usize], clipbot[x as usize], None);
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    /// Draws the strips of one column (§8.3). `limit` stops reading at an end of memory (composite textures).
    #[allow(clippy::too_many_arguments)]
    fn draw_masked_column(
        &mut self,
        screen: &mut [u8],
        x: i32,
        col: &Mem,
        sprtopscreen: Fixed,
        spryscale: Fixed,
        texturemid: Fixed,
        iscale: Fixed,
        colormap: Option<usize>,
        trans: usize,
        ceilclip: i16,
        floorclip: i16,
        limit: Option<usize>,
    ) {
        let mut p: isize = 0;
        let mut guard = 0;
        loop {
            if let Some(lim) = limit {
                if col.pos + p < 0 || (col.pos + p) as usize >= lim {
                    break;
                }
            }
            let topdelta = col.at(p) as i32;
            if topdelta == 0xff {
                break;
            }
            guard += 1;
            if guard > 1000 || (col.pos + p) as usize >= col.data.len() {
                break;
            }
            let length = col.at(p + 1) as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> 16;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> 16;
            if yh >= floorclip as i32 {
                yh = floorclip as i32 - 1;
            }
            if yl <= ceilclip as i32 {
                yl = ceilclip as i32 + 1;
            }
            if yl <= yh {
                let src = Mem { data: col.data.clone(), pos: col.pos + p + 3 };
                let tm = texturemid.wrapping_sub(topdelta << 16);
                match colormap {
                    None => self.draw_fuzz_column(screen, x, yl, yh),
                    Some(cm) => {
                        self.check_column_range(yl, yh);
                        let mut frac = tm.wrapping_add((yl - self.centery).wrapping_mul(iscale));
                        for y in yl..=yh {
                            let c = if trans != 0 {
                                let k = (frac >> 16) as isize;
                                self.data.translations[trans - 1][src.at(k) as usize]
                            } else {
                                src.at(((frac >> 16) & 127) as isize)
                            };
                            let c = self.data.colormaps[cm + c as usize];
                            self.put(screen, x, y, c);
                            frac = frac.wrapping_add(iscale);
                        }
                    }
                }
            }
            p += length as isize + 4;
        }
    }

    fn draw_fuzz_column(&mut self, screen: &mut [u8], x: i32, mut yl: i32, mut yh: i32) {
        if yl == 0 {
            yl = 1;
        }
        if yh == self.viewheight - 1 {
            yh = self.viewheight - 2;
        }
        if yh < yl {
            return;
        }
        self.check_column_range(yl, yh);
        let sx = (self.viewwindowx + (x << self.detailshift)) as usize;
        for y in yl..=yh {
            let off = FUZZTABLE[self.fuzzpos] * SCREENWIDTH as i32;
            for k in 0..(1 << self.detailshift) {
                let o = ((self.viewwindowy + y) as usize) * SCREENWIDTH + sx + k;
                let src = (o as i32 + off) as usize;
                screen[o] = self.data.colormaps[6 * 256 + screen[src] as usize];
            }
            self.fuzzpos += 1;
            if self.fuzzpos == 50 {
                self.fuzzpos = 0;
            }
        }
    }

    fn render_masked_seg_range(&mut self, g: &Game, screen: &mut [u8], ds: &DrawSeg, x1: i32, x2: i32) {
        let seg = g.level.segs[ds.curline];
        let front = &g.level.sectors[seg.frontsector];
        let Some(bsi) = seg.backsector else { return };
        let back = &g.level.sectors[bsi];
        let side = g.level.sides[seg.sidedef];
        let texnum = g.texturetranslation[side.midtexture as usize] as usize;
        let walllights = self.wall_lights(g, seg.frontsector, &seg);
        let Clip::Open(mbase) = ds.maskedtexturecol else { return };
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(ds.scalestep));
        let theight = self.data.textures[texnum].height << 16;
        let mut texturemid = if g.level.lines[seg.linedef].flags & ML_DONTPEGBOTTOM != 0 {
            front.floorheight.max(back.floorheight).wrapping_add(theight).wrapping_sub(self.viewz)
        } else {
            front.ceilingheight.min(back.ceilingheight).wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        for x in x1..=x2 {
            let mi = (mbase + x as isize) as usize;
            let tc = self.openings[mi];
            if tc != i16::MAX {
                let cm = match self.fixedcolormap {
                    Some(f) => f,
                    None => walllights[((spryscale as u32) >> 12).min(47) as usize],
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32).max(1)) as i32;
                let t = &self.data.textures[texnum];
                let colidx = (tc as i32 & t.widthmask) as usize;
                let mem = t.columns[colidx].clone();
                let comp = t.composite[colidx];
                let col = Mem { data: mem.data.clone(), pos: mem.pos - 3 };
                let ceil = self.clip_value(ds.sprtopclip, x);
                let floor = self.clip_value(ds.sprbottomclip, x);
                if !(comp && col.pos < 0) {
                    let limit = if comp { Some(mem.data.len() - 24) } else { None };
                    self.draw_masked_column(screen, x, &col, sprtopscreen, spryscale, texturemid, iscale, Some(cm), 0, ceil, floor, limit);
                }
                self.openings[mi] = i16::MAX;
            }
            spryscale = spryscale.wrapping_add(ds.scalestep);
        }
    }

    fn draw_player_sprites(&mut self, g: &Game, screen: &mut [u8]) {
        let p = &g.players[g.displayplayer];
        let mo = &g.mobjs[p.mo as usize];
        let sec = g.level.subsectors[mo.subsector].sector;
        let lightnum = ((g.level.sectors[sec].lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
        self.spritelights = self.scalelight[lightnum];
        let cliptop = [-1i16; 320];
        let clipbot = [self.viewheight as i16; 320];
        for i in 0..2 {
            let psp = p.psprites[i];
            if psp.state == 0 {
                continue;
            }
            let st = g.defs.states[psp.state as usize];
            let Some(sprframe) = self.data.sprites.get(st.sprite as usize).and_then(|f| f.get((st.frame & 0x7fff) as usize)).copied() else {
                crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", st.sprite, st.frame));
            };
            let lump = sprframe.lump[0];
            let flip = sprframe.flip[0];
            let info = &self.data.sprite_lumps[lump as usize].0;
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(info.leftoffset << 16);
            let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> 16;
            if x1 > self.viewwidth {
                continue;
            }
            tx = tx.wrapping_add(info.width << 16);
            let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> 16) - 1;
            if x2 < 0 {
                continue;
            }
            let mut vis = VisSprite {
                x1: x1.max(0),
                x2: x2.min(self.viewwidth - 1),
                gx: 0,
                gy: 0,
                gz: 0,
                gzt: 0,
                startfrac: 0,
                scale: self.pspritescale << self.detailshift,
                xiscale: self.pspriteiscale,
                texturemid: (100 << 16) + FRACUNIT / 2 - (psp.sy - (info.topoffset << 16)),
                patch: lump as usize,
                colormap: None,
                flags: 0,
            };
            if flip {
                vis.xiscale = self.pspriteiscale.wrapping_neg();
                vis.startfrac = (info.width << 16) - 1;
            }
            if vis.x1 > x1 {
                vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
            }
            let inv = p.powers[PW_INVISIBILITY];
            vis.colormap = if inv > 4 * 32 || inv & 8 != 0 {
                None
            } else if let Some(f) = self.fixedcolormap {
                Some(f)
            } else if st.frame & 0x8000 != 0 {
                Some(0)
            } else {
                Some(self.spritelights[47])
            };
            self.draw_vis_sprite(g, screen, &vis, &cliptop, &clipbot);
        }
    }
}
