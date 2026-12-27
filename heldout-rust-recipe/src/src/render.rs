//! The 3D picture (chapter 09).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use std::rc::Rc;

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;
const MAXVISPLANES: usize = 128;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXOPENINGS: usize = SCREENWIDTH * 64;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
const LIGHTLEVELS: i32 = 16;
const LIGHTSEGSHIFT: i32 = 4;
const MAXLIGHTSCALE: i32 = 48;
const LIGHTSCALESHIFT: i32 = 12;
const MAXLIGHTZ: i32 = 128;
const LIGHTZSHIFT: i32 = 20;
const NUMCOLORMAPS: i32 = 32;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;

const FUZZTABLE: [i32; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, -1, -1, -1, 1,
    1, 1, 1, -1, 1, 1, -1, 1,
];

/// A source of column bytes: a buffer, a start position, and a limit after which reading stops (for masked composites).
#[derive(Clone)]
pub struct ColSrc { pub buf: Rc<Vec<u8>>, pub start: isize, pub limit: Option<usize> }
impl ColSrc {
    #[inline]
    fn at(&self, i: isize) -> u8 {
        let p = self.start + i;
        if p < 0 { return 0; }
        *self.buf.get(p as usize).unwrap_or(&0)
    }
}

#[derive(Clone)]
struct Visplane { height: Fixed, picnum: i32, lightlevel: i32, minx: i32, maxx: i32, top: Vec<u8>, bottom: Vec<u8> }

#[derive(Clone, Copy)]
enum Clip { None, Fixed(i16), Open(isize) }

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
    patch: i32,
    colormap: i32, // -1 shadow, else offset into colormaps
    mobjflags: i32,
}

#[derive(Default)]
pub struct RState {
    pub screen: Vec<u8>,
    pub setblocks: i32,
    pub setdetail: i32,
    pub setsizeneeded: bool,
    pub viewwidth: i32,
    pub scaledviewwidth: i32,
    pub viewheight: i32,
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
    distscale: Vec<Fixed>,
    yslope: Vec<Fixed>,
    pspritescale: Fixed,
    pspriteiscale: Fixed,
    scalelight: Vec<[i32; 48]>,
    zlight: Vec<[i32; 128]>,
    pub colormaps: Vec<u8>,
    translation: Vec<[u8; 256]>,
    pub fuzzpos: usize,
    // frame
    viewx: Fixed,
    viewy: Fixed,
    viewz: Fixed,
    viewangle: Angle,
    viewsin: Fixed,
    viewcos: Fixed,
    extralight: i32,
    fixedcolormap: i32,
    validcount: i32,
    sector_vc: Vec<i32>,
    solidsegs: Vec<(i32, i32)>,
    /// Counter of closed areas as the original keeps it (09 §15): merging n areas leaves one too many.
    solidsegs_count: i32,
    /// -left / -right (09 §3)
    pub viewangleoffset: Angle,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i16>,
    floorclip: Vec<i16>,
    ceilingclip: Vec<i16>,
    visplanes: Vec<Visplane>,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    spanstart: Vec<i32>,
    basexscale: Fixed,
    baseyscale: Fixed,
    vissprites: Vec<VisSprite>,
    frontsector: usize,
    spritelights: Vec<i32>,
    // wall state
    curline: usize,
    backsector: Option<usize>,
    rw_angle1: Angle,
    pub mapped_lines: Vec<bool>,
}

impl Game {
    fn sec(&self, s: usize) -> &Sector { if s == DUMMY_SECTOR { &self.dummy_sector } else { &self.sectors[s] } }

    pub fn r_init(&mut self) {
        let cm = self.wad.lump_name("COLORMAP").to_vec();
        self.r.colormaps = cm;
        self.r.colormaps.resize(34 * 256, 0);
        self.r.screen = vec![0; SCREENWIDTH * SCREENHEIGHT];
        let mut tr = vec![[0u8; 256]; 3];
        for i in 0..256 {
            for t in 0..3 {
                tr[t][i] = if (0x70..=0x7f).contains(&i) { [0x60, 0x40, 0x20][t] + (i as u8 & 0xf) } else { i as u8 };
            }
        }
        self.r.translation = tr;
        if self.r.setblocks == 0 { self.r.setblocks = 9; }
        self.r.setsizeneeded = true;
        self.r_execute_set_view_size();
    }

    pub fn r_set_view_size(&mut self, blocks: i32, detail: i32) {
        self.r.setsizeneeded = true;
        self.r.setblocks = blocks;
        self.r.setdetail = detail;
    }

    pub fn r_execute_set_view_size(&mut self) {
        let r = &mut self.r;
        r.setsizeneeded = false;
        if r.setblocks == 11 {
            r.scaledviewwidth = 320;
            r.viewheight = 200;
        } else {
            r.scaledviewwidth = r.setblocks * 32;
            r.viewheight = (r.setblocks * 168 / 10) & !7;
        }
        r.detailshift = r.setdetail;
        r.viewwidth = r.scaledviewwidth >> r.detailshift;
        r.centery = r.viewheight / 2;
        r.centerx = r.viewwidth / 2;
        r.centerxfrac = r.centerx << FRACBITS;
        r.centeryfrac = r.centery << FRACBITS;
        r.projection = r.centerxfrac;
        r.viewwindowx = (SCREENWIDTH as i32 - r.scaledviewwidth) >> 1;
        r.viewwindowy = if r.scaledviewwidth == SCREENWIDTH as i32 { 0 } else { (SCREENHEIGHT as i32 - 32 - r.viewheight) >> 1 };
        // texture mapping
        let focallength = fixed_div(r.centerxfrac, FINETANGENT[FINEANGLES / 4 + 2048 / 2]);
        r.viewangletox = vec![0; FINEANGLES / 2];
        for i in 0..FINEANGLES / 2 {
            let t = if FINETANGENT[i] > FRACUNIT * 2 {
                -1
            } else if FINETANGENT[i] < -FRACUNIT * 2 {
                r.viewwidth + 1
            } else {
                let t = fixed_mul(FINETANGENT[i], focallength);
                let t = (r.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                t.clamp(-1, r.viewwidth + 1)
            };
            r.viewangletox[i] = t;
        }
        r.xtoviewangle = vec![0; r.viewwidth as usize + 1];
        for x in 0..=r.viewwidth {
            let mut i = 0;
            while r.viewangletox[i] > x { i += 1; }
            r.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for i in 0..FINEANGLES / 2 {
            if r.viewangletox[i] == -1 { r.viewangletox[i] = 0; } else if r.viewangletox[i] == r.viewwidth + 1 { r.viewangletox[i] = r.viewwidth; }
        }
        r.clipangle = r.xtoviewangle[0];
        r.pspritescale = FRACUNIT * r.viewwidth / SCREENWIDTH as i32;
        r.pspriteiscale = FRACUNIT * SCREENWIDTH as i32 / r.viewwidth;
        r.distscale = (0..r.viewwidth as usize).map(|i| {
            let cosadj = finecosine((r.xtoviewangle[i] >> ANGLETOFINESHIFT) as usize).wrapping_abs();
            fixed_div(FRACUNIT, cosadj)
        }).collect();
        r.yslope = (0..r.viewheight).map(|i| {
            let dy = ((i - r.viewheight / 2) << FRACBITS) + FRACUNIT / 2;
            fixed_div((r.viewwidth << r.detailshift) / 2 * FRACUNIT, dy.wrapping_abs())
        }).collect();
        r.scalelight = vec![[0; 48]; 16];
        r.zlight = vec![[0; 128]; 16];
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS - 1 - i) * 2) * NUMCOLORMAPS / LIGHTLEVELS;
            for j in 0..MAXLIGHTSCALE {
                let level = (startmap - j * SCREENWIDTH as i32 / (r.viewwidth << r.detailshift) / 2).clamp(0, NUMCOLORMAPS - 1);
                r.scalelight[i as usize][j as usize] = level * 256;
            }
            for j in 0..MAXLIGHTZ {
                let scale = fixed_div(SCREENWIDTH as i32 / 2 * FRACUNIT, (j + 1) << LIGHTZSHIFT) >> LIGHTSCALESHIFT;
                let level = (startmap - scale / 2).clamp(0, NUMCOLORMAPS - 1);
                r.zlight[i as usize][j as usize] = level * 256;
            }
        }
        r.floorclip = vec![0; r.viewwidth as usize + 2];
        r.ceilingclip = vec![0; r.viewwidth as usize + 2];
        r.spanstart = vec![0; r.viewheight as usize + 1];
        self.ui.border_count = 3;
    }

    fn tex_column(&self, tex: i32, col: i32) -> ColSrc {
        let t = &self.textures[tex as usize];
        let col = (col & t.widthmask) as usize;
        let lump = t.collump.get(col).copied().unwrap_or(-1);
        let ofs = t.colofs.get(col).copied().unwrap_or(0) as isize;
        if lump > 0 {
            let l = &self.wad.lumps[lump as usize];
            ColSrc { buf: l.data.clone(), start: l.offset as isize + ofs, limit: None }
        } else {
            ColSrc { buf: t.composite_ext.clone(), start: ofs, limit: Some(t.composite.len()) }
        }
    }

    fn sprite_patch(&self, lump: i32) -> (Rc<Vec<u8>>, usize, usize) {
        let l = &self.wad.lumps[(self.firstspritelump + lump) as usize];
        (l.data.clone(), l.offset, l.size)
    }

    pub fn r_render_player_view(&mut self, pn: usize) {
        if self.r.setsizeneeded { self.r_execute_set_view_size(); }
        let mo = match self.players[pn].mo { Some(m) => m, None => return };
        {
            let p = &self.players[pn];
            let m = &self.mobjs[mo];
            let r = &mut self.r;
            r.viewx = m.x;
            r.viewy = m.y;
            r.viewangle = m.angle.wrapping_add(r.viewangleoffset);
            r.extralight = p.extralight;
            r.viewz = p.viewz;
            r.viewsin = finesine((r.viewangle >> ANGLETOFINESHIFT) as usize);
            r.viewcos = finecosine((r.viewangle >> ANGLETOFINESHIFT) as usize);
            r.fixedcolormap = if p.fixedcolormap != 0 { p.fixedcolormap * 256 } else { -1 };
            r.validcount += 1;
            if r.sector_vc.len() != self.sectors.len() { r.sector_vc = vec![0; self.sectors.len()]; }
            if r.mapped_lines.len() != self.lines.len() { r.mapped_lines = vec![false; self.lines.len()]; }
            // clear
            r.solidsegs.clear();
            r.solidsegs.push((-0x7fffffff, -1));
            r.solidsegs.push((r.viewwidth, 0x7fffffff));
            r.solidsegs_count = 2;
            r.drawsegs.clear();
            r.openings.clear();
            for i in 0..r.viewwidth as usize {
                r.floorclip[i] = r.viewheight as i16;
                r.ceilingclip[i] = -1;
            }
            r.visplanes.clear();
            let angle = (r.viewangle.wrapping_sub(ANG90) >> ANGLETOFINESHIFT) as usize;
            r.basexscale = fixed_div(finecosine(angle), r.centerxfrac);
            r.baseyscale = fixed_div(finesine(angle), r.centerxfrac).wrapping_neg();
            r.vissprites.clear();
        }
        if self.nodes.is_empty() {
            self.r_subsector(0);
        } else {
            self.r_render_bsp_node((self.nodes.len() - 1) as u16);
        }
        self.r_draw_planes();
        self.r_draw_masked(pn);
    }

    fn r_render_bsp_node(&mut self, bspnum: u16) {
        if bspnum & NF_SUBSECTOR != 0 {
            if bspnum == 0xffff { self.r_subsector(0); } else { self.r_subsector((bspnum & !NF_SUBSECTOR) as usize); }
            return;
        }
        let node = self.nodes[bspnum as usize];
        let side = crate::map::point_on_node_side(self.r.viewx, self.r.viewy, &node) as usize;
        self.r_render_bsp_node(node.children[side]);
        if self.r_check_bbox(&node.bbox[side ^ 1]) {
            self.r_render_bsp_node(node.children[side ^ 1]);
        }
    }

    fn r_check_bbox(&self, b: &[Fixed; 4]) -> bool {
        const CHECK: [[usize; 4]; 11] = [[3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0; 4], [2, 0, 2, 1], [0; 4], [3, 1, 3, 0], [0; 4], [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0]];
        let r = &self.r;
        let boxx = if r.viewx <= b[BOXLEFT] { 0 } else if r.viewx < b[BOXRIGHT] { 1 } else { 2 };
        let boxy = if r.viewy >= b[BOXTOP] { 0 } else if r.viewy > b[BOXBOTTOM] { 1 } else { 2 };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 { return true; }
        let c = CHECK[boxpos];
        let (x1, y1, x2, y2) = (b[c[0]], b[c[1]], b[c[2]], b[c[3]]);
        let mut angle1 = point_to_angle2(r.viewx, r.viewy, x1, y1).wrapping_sub(r.viewangle);
        let mut angle2 = point_to_angle2(r.viewx, r.viewy, x2, y2).wrapping_sub(r.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 { return true; }
        let mut tspan = angle1.wrapping_add(r.clipangle);
        if tspan > r.clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(r.clipangle.wrapping_mul(2));
            if tspan >= span { return false; }
            angle1 = r.clipangle;
        }
        tspan = r.clipangle.wrapping_sub(angle2);
        if tspan > r.clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(r.clipangle.wrapping_mul(2));
            if tspan >= span { return false; }
            angle2 = r.clipangle.wrapping_neg();
        }
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let sx1 = r.viewangletox[a1];
        let mut sx2 = r.viewangletox[a2];
        if sx1 == sx2 { return false; }
        sx2 -= 1;
        let mut i = 0;
        while r.solidsegs[i].1 < sx2 { i += 1; }
        if sx1 >= r.solidsegs[i].0 && sx2 <= r.solidsegs[i].1 { return false; }
        true
    }

    fn r_find_plane(&mut self, mut height: Fixed, picnum: i32, mut lightlevel: i32) -> usize {
        if picnum == self.skyflatnum {
            height = 0;
            lightlevel = 0;
        }
        let r = &mut self.r;
        for (i, p) in r.visplanes.iter().enumerate() {
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel { return i; }
        }
        if r.visplanes.len() == MAXVISPLANES { fatal("R_FindPlane: no more visplanes"); }
        let w = r.viewwidth as usize + 2;
        r.visplanes.push(Visplane { height, picnum, lightlevel, minx: SCREENWIDTH as i32, maxx: -1, top: vec![0xff; w + 1], bottom: vec![0; w + 1] });
        r.visplanes.len() - 1
    }

    fn r_check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let r = &mut self.r;
        let p = &r.visplanes[pl];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if p.top[(x + 1) as usize] != 0xff { break; }
            x += 1;
        }
        if x > intrh {
            let p = &mut r.visplanes[pl];
            p.minx = unionl;
            p.maxx = unionh;
            return pl;
        }
        if r.visplanes.len() == MAXVISPLANES { fatal("R_FindPlane: no more visplanes"); }
        let w = r.viewwidth as usize + 2;
        let (h, pic, ll) = (p.height, p.picnum, p.lightlevel);
        r.visplanes.push(Visplane { height: h, picnum: pic, lightlevel: ll, minx: start, maxx: stop, top: vec![0xff; w + 1], bottom: vec![0; w + 1] });
        r.visplanes.len() - 1
    }

    fn r_subsector(&mut self, num: usize) {
        let sub = self.subsectors[num];
        let fs = sub.sector;
        self.r.frontsector = fs;
        let s = self.sectors[fs].clone();
        self.r.floorplane = if s.floorheight < self.r.viewz { Some(self.r_find_plane(s.floorheight, s.floorpic, s.lightlevel)) } else { None };
        self.r.ceilingplane = if s.ceilingheight > self.r.viewz || s.ceilingpic == self.skyflatnum {
            Some(self.r_find_plane(s.ceilingheight, s.ceilingpic, s.lightlevel))
        } else { None };
        self.r_add_sprites(fs);
        for i in 0..sub.numlines {
            self.r_add_line(sub.firstline + i);
        }
        if self.r.solidsegs_count > 32 { fatal("R_Subsector: solidsegs overflow"); }
    }

    fn r_add_line(&mut self, segi: usize) {
        let seg = self.segs[segi].clone();
        self.r.curline = segi;
        let r = &self.r;
        let mut angle1 = point_to_angle2(r.viewx, r.viewy, seg.v1.x, seg.v1.y);
        let mut angle2 = point_to_angle2(r.viewx, r.viewy, seg.v2.x, seg.v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 { return; }
        let rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(r.viewangle);
        angle2 = angle2.wrapping_sub(r.viewangle);
        let mut tspan = angle1.wrapping_add(r.clipangle);
        if tspan > r.clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(r.clipangle.wrapping_mul(2));
            if tspan >= span { return; }
            angle1 = r.clipangle;
        }
        tspan = r.clipangle.wrapping_sub(angle2);
        if tspan > r.clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(r.clipangle.wrapping_mul(2));
            if tspan >= span { return; }
            angle2 = r.clipangle.wrapping_neg();
        }
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let x1 = r.viewangletox[a1];
        let x2 = r.viewangletox[a2];
        if x1 == x2 { return; }
        self.r.rw_angle1 = rw_angle1;
        self.r.backsector = seg.backsector;
        let front = self.sectors[self.r.frontsector].clone();
        let solid = match seg.backsector {
            None => true,
            Some(b) => {
                let back = self.sec(b);
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    true
                } else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    false
                } else {
                    if back.ceilingpic == front.ceilingpic && back.floorpic == front.floorpic && back.lightlevel == front.lightlevel && self.sides[seg.sidedef].midtexture == 0 {
                        return;
                    }
                    false
                }
            }
        };
        if solid { self.r_clip_solid(x1, x2 - 1); } else { self.r_clip_pass(x1, x2 - 1); }
    }

    fn r_clip_solid(&mut self, first: i32, last: i32) {
        let mut start = 0;
        while self.r.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.r.solidsegs[start].0 {
            if last < self.r.solidsegs[start].0 - 1 {
                self.r_store_wall_range(first, last);
                self.r.solidsegs.insert(start, (first, last));
                self.r.solidsegs_count += 1;
                return;
            }
            let sf = self.r.solidsegs[start].0;
            self.r_store_wall_range(first, sf - 1);
            self.r.solidsegs[start].0 = first;
        }
        if last <= self.r.solidsegs[start].1 { return; }
        let mut next = start;
        loop {
            if last >= self.r.solidsegs[next + 1].0 - 1 {
                let (a, b) = (self.r.solidsegs[next].1 + 1, self.r.solidsegs[next + 1].0 - 1);
                self.r_store_wall_range(a, b);
                next += 1;
                if last <= self.r.solidsegs[next].1 {
                    self.r.solidsegs[start].1 = self.r.solidsegs[next].1;
                    break;
                }
            } else {
                let a = self.r.solidsegs[next].1 + 1;
                self.r_store_wall_range(a, last);
                self.r.solidsegs[start].1 = last;
                break;
            }
        }
        if next == start { return; }
        self.r.solidsegs.drain(start + 1..=next);
        // the original's crunch copies one entry too many (09 §15): n areas change the count by 2 - n
        self.r.solidsegs_count += 1 - (next - start) as i32;
    }

    fn r_clip_pass(&mut self, first: i32, last: i32) {
        let mut start = 0;
        while self.r.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.r.solidsegs[start].0 {
            if last < self.r.solidsegs[start].0 - 1 {
                self.r_store_wall_range(first, last);
                return;
            }
            let sf = self.r.solidsegs[start].0;
            self.r_store_wall_range(first, sf - 1);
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

    fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx = x.wrapping_sub(self.r.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.r.viewy).wrapping_abs();
        if dy > dx { std::mem::swap(&mut dx, &mut dy); }
        if dx == 0 { return 0; }
        let idx = (fixed_div(dy, dx) >> 5) as usize;
        let angle = (TANTOANGLE[idx.min(2048)].wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        fixed_div(dx, finesine(angle))
    }

    fn scale_from_global_angle(&self, visangle: Angle, normalangle: Angle, distance: Fixed) -> Fixed {
        let r = &self.r;
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(r.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(normalangle));
        let sinea = finesine((anglea >> ANGLETOFINESHIFT) as usize);
        let sineb = finesine((angleb >> ANGLETOFINESHIFT) as usize);
        let num = fixed_mul(r.projection, sineb) << r.detailshift;
        let den = fixed_mul(distance, sinea);
        if den > num >> 16 {
            let s = fixed_div(num, den);
            s.clamp(256, 64 * FRACUNIT)
        } else {
            64 * FRACUNIT
        }
    }

    fn texheight(&self, t: i32) -> Fixed { (self.textures.get(t as usize).map(|t| t.height).unwrap_or(0)) << FRACBITS }

    fn r_store_wall_range(&mut self, start: i32, stop: i32) {
        if self.r.drawsegs.len() == MAXDRAWSEGS { return; }
        let segi = self.r.curline;
        let seg = self.segs[segi].clone();
        let side = self.sides[seg.sidedef].clone();
        let line = seg.linedef;
        self.r.mapped_lines[line] = true;
        let rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (rw_normalangle.wrapping_sub(self.r.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 { offsetangle = ANG90; }
        let distangle = ANG90.wrapping_sub(offsetangle);
        let hyp = self.point_to_dist(seg.v1.x, seg.v1.y);
        let sineval = finesine((distangle >> ANGLETOFINESHIFT) as usize);
        let rw_distance = fixed_mul(hyp, sineval);
        let viewangle = self.r.viewangle;
        let rw_scale0 = self.scale_from_global_angle(viewangle.wrapping_add(self.r.xtoviewangle[start as usize]), rw_normalangle, rw_distance);
        let (scale2, scalestep) = if stop > start {
            let s2 = self.scale_from_global_angle(viewangle.wrapping_add(self.r.xtoviewangle[stop as usize]), rw_normalangle, rw_distance);
            (s2, s2.wrapping_sub(rw_scale0) / (stop - start))
        } else {
            (rw_scale0, 0)
        };
        let fs = self.sectors[self.r.frontsector].clone();
        let viewz = self.r.viewz;
        let mut worldtop = fs.ceilingheight.wrapping_sub(viewz);
        let mut worldbottom = fs.floorheight.wrapping_sub(viewz);
        let mut midtexture = 0;
        let mut toptexture = 0;
        let mut bottomtexture = 0;
        let mut maskedtexture = false;
        let mut ds = DrawSeg {
            curline: segi, x1: start, x2: stop, scale1: rw_scale0, scale2, scalestep, silhouette: 0, bsilheight: 0, tsilheight: 0,
            sprtopclip: Clip::None, sprbottomclip: Clip::None, maskedtexturecol: None,
        };
        let mut rw_midtexturemid = 0;
        let mut rw_toptexturemid = 0;
        let mut rw_bottomtexturemid = 0;
        let mut markfloor;
        let mut markceiling;
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let lflags = self.lines[line].flags;
        let vh = self.r.viewheight as i16;
        let mut maskedcol_base: isize = 0;
        match seg.backsector {
            None => {
                midtexture = self.texturetranslation[side.midtexture as usize];
                markfloor = true;
                markceiling = true;
                if lflags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = fs.floorheight.wrapping_add(self.texheight(side.midtexture));
                    rw_midtexturemid = vtop.wrapping_sub(viewz);
                } else {
                    rw_midtexturemid = worldtop;
                }
                rw_midtexturemid = rw_midtexturemid.wrapping_add(side.rowoffset);
                ds.silhouette = SIL_TOP | SIL_BOTTOM;
                ds.sprtopclip = Clip::Fixed(vh);
                ds.sprbottomclip = Clip::Fixed(-1);
                ds.bsilheight = i32::MAX;
                ds.tsilheight = i32::MIN;
            }
            Some(b) => {
                let bs = self.sec(b).clone();
                if fs.floorheight > bs.floorheight {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = fs.floorheight;
                } else if bs.floorheight > viewz {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = i32::MAX;
                }
                if fs.ceilingheight < bs.ceilingheight {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = fs.ceilingheight;
                } else if bs.ceilingheight < viewz {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = i32::MIN;
                }
                if bs.ceilingheight <= fs.floorheight {
                    ds.sprbottomclip = Clip::Fixed(-1);
                    ds.bsilheight = i32::MAX;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if bs.floorheight >= fs.ceilingheight {
                    ds.sprtopclip = Clip::Fixed(vh);
                    ds.tsilheight = i32::MIN;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = bs.ceilingheight.wrapping_sub(viewz);
                worldlow = bs.floorheight.wrapping_sub(viewz);
                if fs.ceilingpic == self.skyflatnum && bs.ceilingpic == self.skyflatnum { worldtop = worldhigh; }
                markfloor = worldlow != worldbottom || bs.floorpic != fs.floorpic || bs.lightlevel != fs.lightlevel;
                markceiling = worldhigh != worldtop || bs.ceilingpic != fs.ceilingpic || bs.lightlevel != fs.lightlevel;
                if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight {
                    markceiling = true;
                    markfloor = true;
                }
                if worldhigh < worldtop {
                    toptexture = self.texturetranslation[side.toptexture as usize];
                    if lflags & ML_DONTPEGTOP != 0 {
                        rw_toptexturemid = worldtop;
                    } else {
                        let vtop = bs.ceilingheight.wrapping_add(self.texheight(side.toptexture));
                        rw_toptexturemid = vtop.wrapping_sub(viewz);
                    }
                }
                if worldlow > worldbottom {
                    bottomtexture = self.texturetranslation[side.bottomtexture as usize];
                    rw_bottomtexturemid = if lflags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
                }
                rw_toptexturemid = rw_toptexturemid.wrapping_add(side.rowoffset);
                rw_bottomtexturemid = rw_bottomtexturemid.wrapping_add(side.rowoffset);
                if side.midtexture != 0 {
                    maskedtexture = true;
                    maskedcol_base = self.r.openings.len() as isize - start as isize;
                    ds.maskedtexturecol = Some(maskedcol_base);
                    let n = (stop + 1 - start) as usize;
                    self.r.openings.extend(std::iter::repeat(0).take(n));
                }
            }
        }
        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture;
        let mut rw_offset = 0;
        let mut rw_centerangle = 0;
        let mut walllights = [0i32; 48];
        if segtextured {
            let mut offsetangle = rw_normalangle.wrapping_sub(self.r.rw_angle1);
            if offsetangle > ANG180 { offsetangle = offsetangle.wrapping_neg(); }
            if offsetangle > ANG90 { offsetangle = ANG90; }
            let sineval = finesine((offsetangle >> ANGLETOFINESHIFT) as usize);
            rw_offset = fixed_mul(hyp, sineval);
            if rw_normalangle.wrapping_sub(self.r.rw_angle1) < ANG180 { rw_offset = rw_offset.wrapping_neg(); }
            rw_offset = rw_offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            rw_centerangle = ANG90.wrapping_add(viewangle).wrapping_sub(rw_normalangle);
            walllights = self.wall_lights(fs.lightlevel, &seg);
        }
        if fs.floorheight >= viewz { markfloor = false; }
        if fs.ceilingheight <= viewz && fs.ceilingpic != self.skyflatnum { markceiling = false; }
        worldtop >>= 4;
        worldbottom >>= 4;
        let cy4 = self.r.centeryfrac >> 4;
        let topstep = fixed_mul(scalestep, worldtop).wrapping_neg();
        let mut topfrac = cy4.wrapping_sub(fixed_mul(worldtop, rw_scale0));
        let bottomstep = fixed_mul(scalestep, worldbottom).wrapping_neg();
        let mut bottomfrac = cy4.wrapping_sub(fixed_mul(worldbottom, rw_scale0));
        let mut pixhigh = 0;
        let mut pixhighstep = 0;
        let mut pixlow = 0;
        let mut pixlowstep = 0;
        if seg.backsector.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = cy4.wrapping_sub(fixed_mul(worldhigh, rw_scale0));
                pixhighstep = fixed_mul(scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                pixlow = cy4.wrapping_sub(fixed_mul(worldlow, rw_scale0));
                pixlowstep = fixed_mul(scalestep, worldlow).wrapping_neg();
            }
        }
        if markceiling {
            if let Some(cp) = self.r.ceilingplane { self.r.ceilingplane = Some(self.r_check_plane(cp, start, stop)); }
        }
        if markfloor {
            if let Some(fp) = self.r.floorplane { self.r.floorplane = Some(self.r_check_plane(fp, start, stop)); }
        }
        // the seg loop
        let mut rw_scale = rw_scale0;
        let fixedcm = self.r.fixedcolormap;
        for x in start..=stop {
            let xu = x as usize;
            let cc = self.r.ceilingclip[xu] as i32;
            let fc = self.r.floorclip[xu] as i32;
            let mut yl = (topfrac.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
            if yl < cc + 1 { yl = cc + 1; }
            if markceiling {
                if let Some(cp) = self.r.ceilingplane {
                    let top = cc + 1;
                    let mut bottom = yl - 1;
                    if bottom >= fc { bottom = fc - 1; }
                    if top <= bottom {
                        let p = &mut self.r.visplanes[cp];
                        p.top[xu + 1] = top as u8;
                        p.bottom[xu + 1] = bottom as u8;
                    }
                }
            }
            let mut yh = bottomfrac >> HEIGHTBITS;
            if yh >= fc { yh = fc - 1; }
            if markfloor {
                if let Some(fp) = self.r.floorplane {
                    let mut top = yh + 1;
                    let bottom = fc - 1;
                    if top <= cc { top = cc + 1; }
                    if top <= bottom {
                        let p = &mut self.r.visplanes[fp];
                        p.top[xu + 1] = top as u8;
                        p.bottom[xu + 1] = bottom as u8;
                    }
                }
            }
            let mut texturecolumn = 0;
            let mut colormap = 0;
            let mut iscale: u32 = 0;
            if segtextured {
                let angle = (rw_centerangle.wrapping_add(self.r.xtoviewangle[xu]) >> ANGLETOFINESHIFT) as i64;
                texturecolumn = rw_offset.wrapping_sub(fixed_mul(tangent_ext(angle), rw_distance)) >> FRACBITS;
                let mut index = ((rw_scale as u32) >> LIGHTSCALESHIFT) as i32;
                if index >= MAXLIGHTSCALE { index = MAXLIGHTSCALE - 1; }
                colormap = if fixedcm >= 0 { fixedcm } else { walllights[index as usize] };
                iscale = 0xffff_ffffu32 / (rw_scale as u32).max(1);
            }
            if midtexture != 0 {
                let src = self.tex_column(midtexture, texturecolumn);
                self.draw_column(x, yl, yh, rw_midtexturemid, iscale as i32, &src, colormap);
                self.r.ceilingclip[xu] = vh;
                self.r.floorclip[xu] = -1;
            } else {
                if toptexture != 0 {
                    let mut mid = pixhigh >> HEIGHTBITS;
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    if mid >= fc { mid = fc - 1; }
                    if mid >= yl {
                        let src = self.tex_column(toptexture, texturecolumn);
                        self.draw_column(x, yl, mid, rw_toptexturemid, iscale as i32, &src, colormap);
                        self.r.ceilingclip[xu] = mid as i16;
                    } else {
                        self.r.ceilingclip[xu] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.r.ceilingclip[xu] = (yl - 1) as i16;
                }
                if bottomtexture != 0 {
                    let mut mid = (pixlow.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
                    pixlow = pixlow.wrapping_add(pixlowstep);
                    let cc2 = self.r.ceilingclip[xu] as i32;
                    if mid <= cc2 { mid = cc2 + 1; }
                    if mid <= yh {
                        let src = self.tex_column(bottomtexture, texturecolumn);
                        self.draw_column(x, mid, yh, rw_bottomtexturemid, iscale as i32, &src, colormap);
                        self.r.floorclip[xu] = mid as i16;
                    } else {
                        self.r.floorclip[xu] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.r.floorclip[xu] = (yh + 1) as i16;
                }
                if maskedtexture {
                    self.r.openings[(maskedcol_base + x as isize) as usize] = texturecolumn as i16;
                }
            }
            rw_scale = rw_scale.wrapping_add(scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
        }
        let n = (stop + 1 - start) as usize;
        if (ds.silhouette & SIL_TOP != 0 || maskedtexture) && matches!(ds.sprtopclip, Clip::None) {
            let base = self.r.openings.len() as isize - start as isize;
            for x in start..=stop { let v = self.r.ceilingclip[x as usize]; self.r.openings.push(v); }
            ds.sprtopclip = Clip::Open(base);
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || maskedtexture) && matches!(ds.sprbottomclip, Clip::None) {
            let base = self.r.openings.len() as isize - start as isize;
            for x in start..=stop { let v = self.r.floorclip[x as usize]; self.r.openings.push(v); }
            ds.sprbottomclip = Clip::Open(base);
        }
        let _ = n;
        if maskedtexture && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = i32::MIN;
        }
        if maskedtexture && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = i32::MAX;
        }
        self.r.drawsegs.push(ds);
    }

    fn wall_lights(&self, lightlevel: i32, seg: &Seg) -> [i32; 48] {
        let mut lightnum = (lightlevel >> LIGHTSEGSHIFT) + self.r.extralight;
        if seg.v1.y == seg.v2.y { lightnum -= 1; } else if seg.v1.x == seg.v2.x { lightnum += 1; }
        let lightnum = lightnum.clamp(0, LIGHTLEVELS - 1);
        self.r.scalelight[lightnum as usize]
    }

    /// Draws one wall or sky column (R_DrawColumn), with 127 wrap.
    fn draw_column(&mut self, x: i32, yl: i32, yh: i32, texturemid: Fixed, iscale: Fixed, src: &ColSrc, colormap: i32) {
        let count = yh - yl;
        if count < 0 { return; }
        let r = &mut self.r;
        if x as u32 >= SCREENWIDTH as u32 || yl < 0 || yh >= SCREENHEIGHT as i32 { fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x)); }
        let mut frac = texturemid.wrapping_add((yl - r.centery).wrapping_mul(iscale));
        let d = r.detailshift;
        let sx = (r.viewwindowx + (x << d)) as usize;
        let cm = colormap as usize;
        // Fast path: high detail, the 128 texels of the column and the 256 colormap entries lie inside their
        // buffers, and every row of the column is on the screen. Checks once per column instead of per pixel.
        if d == 0 && src.start >= 0 {
            let ts = src.start as usize;
            let o0 = (r.viewwindowy + yl) as usize * SCREENWIDTH + sx;
            let olast = (r.viewwindowy + yh) as usize * SCREENWIDTH + sx;
            if ts + 128 <= src.buf.len() && cm + 256 <= r.colormaps.len() && olast < r.screen.len() {
                let tex: &[u8; 128] = src.buf[ts..ts + 128].try_into().unwrap();
                let cmap: &[u8; 256] = r.colormaps[cm..cm + 256].try_into().unwrap();
                for px in r.screen[o0..=olast].iter_mut().step_by(SCREENWIDTH) {
                    *px = cmap[tex[((frac >> FRACBITS) & 127) as usize] as usize];
                    frac = frac.wrapping_add(iscale);
                }
                return;
            }
        }
        for y in yl..=yh {
            let c = r.colormaps[cm + src.at(((frac >> FRACBITS) & 127) as isize) as usize];
            let o = (r.viewwindowy + y) as usize * SCREENWIDTH + sx;
            if o < r.screen.len() {
                r.screen[o] = c;
                if d == 1 && o + 1 < r.screen.len() { r.screen[o + 1] = c; }
            }
            frac = frac.wrapping_add(iscale);
        }
    }

    fn r_draw_planes(&mut self) {
        if self.r.openings.len() > MAXOPENINGS { fatal("R_DrawPlanes: opening overflow"); }
        let planes = std::mem::take(&mut self.r.visplanes);
        for pl in planes.iter() {
            if pl.minx > pl.maxx { continue; }
            if pl.picnum == self.skyflatnum {
                let iscale = self.r.pspriteiscale >> self.r.detailshift;
                let sky = self.skytexture;
                for x in pl.minx..=pl.maxx {
                    let yl = pl.top[(x + 1) as usize] as i32;
                    let yh = pl.bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = (self.r.viewangle.wrapping_add(self.r.xtoviewangle[x as usize]) >> 22) as i32;
                        let src = self.tex_column(sky, angle);
                        self.draw_column(x, yl, yh, 100 * FRACUNIT, iscale, &src, 0);
                    }
                }
                continue;
            }
            let flatlump = self.firstflat + self.flattranslation[pl.picnum as usize];
            let flat: Vec<u8> = {
                let mut f = self.wad.lump(flatlump as usize).to_vec();
                f.resize(4096, 0);
                f
            };
            let planeheight = pl.height.wrapping_sub(self.r.viewz).wrapping_abs();
            let light = ((pl.lightlevel >> LIGHTSEGSHIFT) + self.r.extralight).clamp(0, LIGHTLEVELS - 1);
            let mut top = pl.top.clone();
            let bottom = &pl.bottom;
            top[(pl.maxx + 2) as usize] = 0xff;
            top[pl.minx as usize] = 0xff;
            let stop = pl.maxx + 1;
            for x in pl.minx..=stop {
                let i = (x + 1) as usize;
                let mut t1 = top[i - 1] as i32;
                let mut b1 = bottom[i - 1] as i32;
                let mut t2 = top[i] as i32;
                let mut b2 = bottom[i] as i32;
                while t1 < t2 && t1 <= b1 {
                    let s = self.r.spanstart[t1 as usize];
                    self.map_plane(t1, s, x - 1, planeheight, light, &flat);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    let s = self.r.spanstart[b1 as usize];
                    self.map_plane(b1, s, x - 1, planeheight, light, &flat);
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
        }
        self.r.visplanes = planes;
    }

    fn map_plane(&mut self, y: i32, x1: i32, x2: i32, planeheight: Fixed, light: i32, flat: &[u8]) {
        let r = &mut self.r;
        if y as usize >= r.yslope.len() { return; }
        let distance = fixed_mul(planeheight, r.yslope[y as usize]);
        let xstep = fixed_mul(distance, r.basexscale);
        let ystep = fixed_mul(distance, r.baseyscale);
        let length = fixed_mul(distance, r.distscale[x1 as usize]);
        let angle = (r.viewangle.wrapping_add(r.xtoviewangle[x1 as usize]) >> ANGLETOFINESHIFT) as usize;
        let xfrac = r.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let yfrac = r.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let colormap = if r.fixedcolormap >= 0 {
            r.fixedcolormap
        } else {
            let mut index = ((distance as u32) >> LIGHTZSHIFT) as i32;
            if index >= MAXLIGHTZ { index = MAXLIGHTZ - 1; }
            r.zlight[light as usize][index as usize]
        } as usize;
        let mut position: u32 = (((xfrac << 10) as u32) & 0xffff0000) | (((yfrac >> 6) as u32) & 0xffff);
        let step: u32 = (((xstep << 10) as u32) & 0xffff0000) | (((ystep >> 6) as u32) & 0xffff);
        let d = r.detailshift;
        let row = (r.viewwindowy + y) as usize * SCREENWIDTH;
        // Fast path: high detail, the whole row is on the screen, the flat has its 4096 bytes and the colormap
        // its 256 entries. Checks once per row instead of per pixel.
        if d == 0 && x1 >= 0 && x1 <= x2 {
            let o1 = row + (r.viewwindowx + x1) as usize;
            let o2 = row + (r.viewwindowx + x2) as usize;
            if o2 < r.screen.len() && flat.len() >= 4096 && colormap + 256 <= r.colormaps.len() {
                let flat: &[u8; 4096] = flat[..4096].try_into().unwrap();
                let cmap: &[u8; 256] = r.colormaps[colormap..colormap + 256].try_into().unwrap();
                for px in r.screen[o1..=o2].iter_mut() {
                    let spot = (((position >> 4) & 0x0fc0) | (position >> 26)) as usize;
                    *px = cmap[flat[spot] as usize];
                    position = position.wrapping_add(step);
                }
                return;
            }
        }
        for x in x1..=x2 {
            let ytemp = (position >> 4) & 0x0fc0;
            let xtemp = position >> 26;
            let spot = (xtemp | ytemp) as usize;
            let c = r.colormaps[colormap + flat[spot] as usize];
            let o = row + (r.viewwindowx + (x << d)) as usize;
            r.screen[o] = c;
            if d == 1 { r.screen[o + 1] = c; }
            position = position.wrapping_add(step);
        }
    }

    // ------------------------------------------------------------ sprites
    fn r_add_sprites(&mut self, sec: usize) {
        if self.r.sector_vc[sec] == self.r.validcount { return; }
        self.r.sector_vc[sec] = self.r.validcount;
        let lightnum = ((self.sectors[sec].lightlevel >> LIGHTSEGSHIFT) + self.r.extralight).clamp(0, LIGHTLEVELS - 1);
        self.r.spritelights = self.r.scalelight[lightnum as usize].to_vec();
        let mut t = self.sectors[sec].thinglist;
        while t != NIL {
            self.r_project_sprite(t);
            t = self.mobjs[t].snext;
        }
    }

    fn r_project_sprite(&mut self, t: usize) {
        let m = &self.mobjs[t];
        let r = &self.r;
        let tr_x = m.x.wrapping_sub(r.viewx);
        let tr_y = m.y.wrapping_sub(r.viewy);
        let gxt = fixed_mul(tr_x, r.viewcos);
        let gyt = fixed_mul(tr_y, r.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < 4 * FRACUNIT { return; }
        let xscale = fixed_div(r.projection, tz);
        let gxt = fixed_mul(tr_x, r.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, r.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) { return; }
        let sprite = m.sprite as usize;
        if sprite >= self.sprites.len() { fatal(&format!("R_ProjectSprite: invalid sprite number {}", sprite)); }
        let fr = (m.frame & 0x7fff) as usize;
        let sd = &self.sprites[sprite];
        if fr >= sd.frames.len() { fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", sprite, m.frame)); }
        let sf = &sd.frames[fr];
        let (lump, flip) = if sf.rotate {
            let ang = point_to_angle2(r.viewx, r.viewy, m.x, m.y);
            let rot = (ang.wrapping_sub(m.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sf.lump[rot], sf.flip[rot])
        } else {
            (sf.lump[0], sf.flip[0])
        };
        if lump < 0 { fatal("R_ProjectSprite: missing sprite lump"); }
        let lu = lump as usize;
        tx = tx.wrapping_sub(self.spriteoffset[lu]);
        let x1 = (r.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS;
        if x1 > r.viewwidth { return; }
        tx = tx.wrapping_add(self.spritewidth[lu]);
        let x2 = ((r.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 { return; }
        if r.vissprites.len() >= MAXVISSPRITES { return; }
        let mut v = VisSprite::default();
        v.mobjflags = m.flags;
        v.scale = xscale << r.detailshift;
        v.gx = m.x;
        v.gy = m.y;
        v.gz = m.z;
        v.gzt = m.z.wrapping_add(self.spritetopoffset[lu]);
        v.texturemid = v.gzt.wrapping_sub(r.viewz);
        v.x1 = x1.max(0);
        v.x2 = if x2 >= r.viewwidth { r.viewwidth - 1 } else { x2 };
        let iscale = fixed_div(FRACUNIT, xscale);
        if flip {
            v.startfrac = self.spritewidth[lu] - 1;
            v.xiscale = iscale.wrapping_neg();
        } else {
            v.startfrac = 0;
            v.xiscale = iscale;
        }
        if v.x1 > x1 { v.startfrac = v.startfrac.wrapping_add(v.xiscale.wrapping_mul(v.x1 - x1)); }
        v.patch = lump;
        v.colormap = if m.flags & MF_SHADOWED != 0 {
            -1
        } else if r.fixedcolormap >= 0 {
            r.fixedcolormap
        } else if m.frame & 0x8000 != 0 {
            0
        } else {
            let mut index = xscale >> (LIGHTSCALESHIFT - r.detailshift);
            if index >= MAXLIGHTSCALE { index = MAXLIGHTSCALE - 1; }
            r.spritelights[index.max(0) as usize]
        };
        self.r.vissprites.push(v);
    }

    fn clip_value(&self, c: Clip, x: i32) -> i16 {
        match c {
            Clip::None => 0,
            Clip::Fixed(v) => v,
            Clip::Open(base) => self.r.openings[(base + x as isize) as usize],
        }
    }

    fn r_draw_masked(&mut self, pn: usize) {
        let mut order: Vec<usize> = (0..self.r.vissprites.len()).collect();
        order.sort_by_key(|&i| self.r.vissprites[i].scale);
        for i in order {
            let spr = self.r.vissprites[i];
            self.r_draw_sprite(&spr);
        }
        for d in (0..self.r.drawsegs.len()).rev() {
            if self.r.drawsegs[d].maskedtexturecol.is_some() {
                let (a, b) = (self.r.drawsegs[d].x1, self.r.drawsegs[d].x2);
                self.r_render_masked_seg_range(d, a, b);
            }
        }
        if self.r.viewangleoffset == 0 { self.r_draw_player_sprites(pn); }
    }

    fn r_draw_sprite(&mut self, spr: &VisSprite) {
        let n = (spr.x2 - spr.x1 + 1).max(0) as usize;
        let mut clipbot = vec![-2i16; n];
        let mut cliptop = vec![-2i16; n];
        for d in (0..self.r.drawsegs.len()).rev() {
            let ds = self.r.drawsegs[d];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol.is_none()) { continue; }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            let seg = &self.segs[ds.curline];
            let _ = seg;
            if scale < spr.scale || (lowscale < spr.scale && self.point_on_seg_side(spr.gx, spr.gy, ds.curline) == 0) {
                if ds.maskedtexturecol.is_some() { self.r_render_masked_seg_range(d, r1, r2); }
                continue;
            }
            let mut sil = ds.silhouette;
            if spr.gz >= ds.bsilheight { sil &= !SIL_BOTTOM; }
            if spr.gzt <= ds.tsilheight { sil &= !SIL_TOP; }
            for x in r1..=r2 {
                let i = (x - spr.x1) as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[i] == -2 { clipbot[i] = self.clip_value(ds.sprbottomclip, x); }
                if sil & SIL_TOP != 0 && cliptop[i] == -2 { cliptop[i] = self.clip_value(ds.sprtopclip, x); }
            }
        }
        let vh = self.r.viewheight as i16;
        for i in 0..n {
            if clipbot[i] == -2 { clipbot[i] = vh; }
            if cliptop[i] == -2 { cliptop[i] = -1; }
        }
        self.r_draw_vis_sprite(spr, &cliptop, &clipbot);
    }

    /// R_PointOnSegSide
    fn point_on_seg_side(&self, x: Fixed, y: Fixed, segi: usize) -> i32 {
        let s = &self.segs[segi];
        let lx = s.v1.x;
        let ly = s.v1.y;
        let ldx = s.v2.x.wrapping_sub(lx);
        let ldy = s.v2.y.wrapping_sub(ly);
        if ldx == 0 { return if x <= lx { (ldy > 0) as i32 } else { (ldy < 0) as i32 }; }
        if ldy == 0 { return if y <= ly { (ldx < 0) as i32 } else { (ldx > 0) as i32 }; }
        let dx = x.wrapping_sub(lx);
        let dy = y.wrapping_sub(ly);
        if (ldy ^ ldx ^ dx ^ dy) as u32 & 0x80000000 != 0 {
            if (ldy ^ dx) as u32 & 0x80000000 != 0 { return 1; }
            return 0;
        }
        let left = fixed_mul(ldy >> FRACBITS, dx);
        let right = fixed_mul(dy, ldx >> FRACBITS);
        if right < left { 0 } else { 1 }
    }

    fn r_draw_vis_sprite(&mut self, v: &VisSprite, cliptop: &[i16], clipbot: &[i16]) {
        let (buf, ofs, size) = self.sprite_patch(v.patch);
        let width = if size >= 2 { i16::from_le_bytes([buf[ofs], buf[ofs + 1]]) as i32 } else { 0 };
        let iscale = v.xiscale.wrapping_abs() >> self.r.detailshift;
        let spryscale = v.scale;
        let sprtopscreen = self.r.centeryfrac.wrapping_sub(fixed_mul(v.texturemid, spryscale));
        let trans = ((v.mobjflags & MF_COLOR) >> 26) as usize;
        let mut frac = v.startfrac;
        for x in v.x1..=v.x2 {
            let texcol = frac >> FRACBITS;
            if texcol < 0 || texcol >= width { fatal(&format!("R_DrawSpriteRange: bad texturecolumn {}", texcol)); }
            let co = ofs + 8 + 4 * texcol as usize;
            let colofs = if co + 4 <= buf.len() { u32::from_le_bytes([buf[co], buf[co + 1], buf[co + 2], buf[co + 3]]) as usize } else { 0 };
            let i = (x - v.x1) as usize;
            let src = ColSrc { buf: buf.clone(), start: (ofs + colofs) as isize, limit: None };
            self.draw_masked_column(x, &src, sprtopscreen, spryscale, iscale, v.texturemid, cliptop[i] as i32, clipbot[i] as i32, v.colormap, trans);
            frac = frac.wrapping_add(v.xiscale);
        }
    }

    /// R_DrawMaskedColumn: posts of a column. `src.start` points at the first post header.
    fn draw_masked_column(&mut self, x: i32, src: &ColSrc, sprtopscreen: Fixed, spryscale: Fixed, iscale: Fixed, texturemid: Fixed, ceilclip: i32, floorclip: i32, colormap: i32, trans: usize) {
        let mut p: isize = 0;
        let mut guard = 0;
        loop {
            if let Some(lim) = src.limit {
                if src.start + p < 0 || (src.start + p) as usize >= lim { return; }
            } else if (src.start + p) as usize >= src.buf.len() {
                return;
            }
            let topdelta = src.at(p);
            if topdelta == 0xff { return; }
            let length = src.at(p + 1) as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            if yh >= floorclip { yh = floorclip - 1; }
            if yl <= ceilclip { yl = ceilclip + 1; }
            if yl <= yh {
                let col = ColSrc { buf: src.buf.clone(), start: src.start + p + 3, limit: None };
                let tm = texturemid.wrapping_sub((topdelta as i32) << FRACBITS);
                if colormap < 0 {
                    self.draw_fuzz_column(x, yl, yh);
                } else if trans != 0 {
                    self.draw_column_trans(x, yl, yh, tm, iscale, &col, colormap, trans);
                } else {
                    self.draw_column(x, yl, yh, tm, iscale, &col, colormap);
                }
            }
            p += length as isize + 4;
            guard += 1;
            if guard > 1024 { return; }
        }
    }

    fn draw_column_trans(&mut self, x: i32, yl: i32, yh: i32, texturemid: Fixed, iscale: Fixed, src: &ColSrc, colormap: i32, trans: usize) {
        let r = &mut self.r;
        if x as u32 >= SCREENWIDTH as u32 || yl < 0 || yh >= SCREENHEIGHT as i32 { fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x)); }
        let mut frac = texturemid.wrapping_add((yl - r.centery).wrapping_mul(iscale));
        let d = r.detailshift;
        let sx = (r.viewwindowx + (x << d)) as usize;
        let t = &r.translation[trans - 1];
        for y in yl..=yh {
            let c = r.colormaps[colormap as usize + t[src.at((frac >> FRACBITS) as isize) as usize] as usize];
            let o = (r.viewwindowy + y) as usize * SCREENWIDTH + sx;
            r.screen[o] = c;
            if d == 1 { r.screen[o + 1] = c; }
            frac = frac.wrapping_add(iscale);
        }
    }

    fn draw_fuzz_column(&mut self, x: i32, mut yl: i32, mut yh: i32) {
        let r = &mut self.r;
        if yl == 0 { yl = 1; }
        if yh == r.viewheight - 1 { yh = r.viewheight - 2; }
        if yh - yl < 0 { return; }
        if x as u32 >= SCREENWIDTH as u32 || yl < 0 || yh >= SCREENHEIGHT as i32 { fatal(&format!("R_DrawFuzzColumn: {} to {} at {}", yl, yh, x)); }
        let d = r.detailshift;
        let sx = (r.viewwindowx + (x << d)) as usize;
        for y in yl..=yh {
            let off = FUZZTABLE[r.fuzzpos] as isize * SCREENWIDTH as isize;
            for k in 0..=(d as usize) {
                let o = (r.viewwindowy + y) as usize * SCREENWIDTH + sx + k;
                let srcp = (o as isize + off).clamp(0, (SCREENWIDTH * SCREENHEIGHT - 1) as isize) as usize;
                r.screen[o] = r.colormaps[6 * 256 + r.screen[srcp] as usize];
            }
            r.fuzzpos += 1;
            if r.fuzzpos == 50 { r.fuzzpos = 0; }
        }
    }

    fn r_render_masked_seg_range(&mut self, d: usize, x1: i32, x2: i32) {
        let ds = self.r.drawsegs[d];
        let seg = self.segs[ds.curline].clone();
        let fs = self.sectors[seg.frontsector].clone();
        let bs = match seg.backsector { Some(b) => self.sec(b).clone(), None => return };
        let side = &self.sides[seg.sidedef];
        let texnum = self.texturetranslation[side.midtexture as usize];
        let rowoffset = side.rowoffset;
        let walllights = self.wall_lights(fs.lightlevel, &seg);
        let base = match ds.maskedtexturecol { Some(b) => b, None => return };
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(ds.scalestep));
        let lflags = self.lines[seg.linedef].flags;
        let mut texturemid = if lflags & ML_DONTPEGBOTTOM != 0 {
            let f = fs.floorheight.max(bs.floorheight);
            f.wrapping_add(self.texheight(texnum)).wrapping_sub(self.r.viewz)
        } else {
            fs.ceilingheight.min(bs.ceilingheight).wrapping_sub(self.r.viewz)
        };
        texturemid = texturemid.wrapping_add(rowoffset);
        for x in x1..=x2 {
            let idx = (base + x as isize) as usize;
            let col = self.r.openings[idx];
            if col != i16::MAX {
                let colormap = if self.r.fixedcolormap >= 0 {
                    self.r.fixedcolormap
                } else {
                    let mut index = spryscale >> LIGHTSCALESHIFT;
                    if index >= MAXLIGHTSCALE { index = MAXLIGHTSCALE - 1; }
                    walllights[index.max(0) as usize]
                };
                let sprtopscreen = self.r.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32).max(1)) as i32;
                let mut src = self.tex_column(texnum, col as i32);
                src.start -= 3;
                if src.limit.is_some() && src.start < 0 { self.r.openings[idx] = i16::MAX; spryscale = spryscale.wrapping_add(ds.scalestep); continue; }
                let ct = self.clip_value(ds.sprtopclip, x) as i32;
                let cb = self.clip_value(ds.sprbottomclip, x) as i32;
                self.draw_masked_column(x, &src, sprtopscreen, spryscale, iscale, texturemid, ct, cb, colormap, 0);
                self.r.openings[idx] = i16::MAX;
            }
            spryscale = spryscale.wrapping_add(ds.scalestep);
        }
    }

    fn r_draw_player_sprites(&mut self, pn: usize) {
        let mo = match self.players[pn].mo { Some(m) => m, None => return };
        let sec = self.sector_of(mo);
        let lightnum = ((self.sectors[sec].lightlevel >> LIGHTSEGSHIFT) + self.r.extralight).clamp(0, LIGHTLEVELS - 1);
        self.r.spritelights = self.r.scalelight[lightnum as usize].to_vec();
        let vw = self.r.viewwidth as usize;
        let top = vec![-1i16; vw];
        let bot = vec![self.r.viewheight as i16; vw];
        for i in 0..2 {
            let psp = self.players[pn].psprites[i];
            if psp.state == 0 { continue; }
            let st = self.states[psp.state as usize];
            let sprite = st.sprite as usize;
            if sprite >= self.sprites.len() { fatal("R_DrawPSprite: invalid sprite number"); }
            let fr = (st.frame & 0x7fff) as usize;
            if fr >= self.sprites[sprite].frames.len() { fatal("R_DrawPSprite: invalid sprite frame"); }
            let sf = &self.sprites[sprite].frames[fr];
            let (lump, flip) = (sf.lump[0], sf.flip[0]);
            if lump < 0 { fatal("R_DrawPSprite: missing sprite lump"); }
            let lu = lump as usize;
            let r = &self.r;
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(self.spriteoffset[lu]);
            let x1 = (r.centerxfrac.wrapping_add(fixed_mul(tx, r.pspritescale))) >> FRACBITS;
            if x1 > r.viewwidth { continue; }
            tx = tx.wrapping_add(self.spritewidth[lu]);
            let x2 = ((r.centerxfrac.wrapping_add(fixed_mul(tx, r.pspritescale))) >> FRACBITS) - 1;
            if x2 < 0 { continue; }
            let mut v = VisSprite::default();
            v.texturemid = (100 << FRACBITS) + FRACUNIT / 2 - (psp.sy.wrapping_sub(self.spritetopoffset[lu]));
            v.x1 = x1.max(0);
            v.x2 = if x2 >= r.viewwidth { r.viewwidth - 1 } else { x2 };
            v.scale = r.pspritescale << r.detailshift;
            if flip {
                v.xiscale = r.pspriteiscale.wrapping_neg();
                v.startfrac = self.spritewidth[lu] - 1;
            } else {
                v.xiscale = r.pspriteiscale;
                v.startfrac = 0;
            }
            if v.x1 > x1 { v.startfrac = v.startfrac.wrapping_add(v.xiscale.wrapping_mul(v.x1 - x1)); }
            v.patch = lump;
            let inv = self.players[pn].powers[PW_INVISIBILITY];
            v.colormap = if inv > 4 * 32 || inv & 8 != 0 {
                -1
            } else if r.fixedcolormap >= 0 {
                r.fixedcolormap
            } else if st.frame & 0x8000 != 0 {
                0
            } else {
                r.spritelights[(MAXLIGHTSCALE - 1) as usize]
            };
            let n = (v.x2 - v.x1 + 1).max(0) as usize;
            let t: Vec<i16> = top[..n.min(vw)].to_vec();
            let b: Vec<i16> = bot[..n.min(vw)].to_vec();
            if n > 0 { self.r_draw_vis_sprite(&v, &t, &b); }
        }
    }
}
