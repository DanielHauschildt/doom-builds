//! Which lines view 0 (the first person picture of the original renderer) would draw at this
//! moment: its BSP walk with the clipping of solid and passable wall ranges, only to mark the
//! lines as seen (ML_MAPPED) for the automap. Nothing is drawn.

use crate::game::*;

const FIELDOFVIEW: usize = 2048;
const MAXDRAWSEGS: usize = 256;

const CHECKCOORD: [[usize; 4]; 12] = [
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
    [0, 0, 0, 0],
];

#[derive(Clone, Copy)]
struct ClipRange {
    first: i32,
    last: i32,
}

struct Walker<'a> {
    lv: &'a Level,
    viewx: Fixed,
    viewy: Fixed,
    viewangle: Angle,
    clipangle: Angle,
    viewangletox: &'a [i32],
    solid: Vec<ClipRange>,
    drawsegs: usize,
    mapped: Vec<usize>,
    curline: usize,
}

/// Tables of R_InitTextureMapping for a view width.
pub struct Mapping {
    pub viewwidth: i32,
    pub viewangletox: Vec<i32>,
    pub clipangle: Angle,
}

pub fn texture_mapping(viewwidth: i32) -> Mapping {
    let centerx = viewwidth / 2;
    let centerxfrac = centerx << FRACBITS;
    let focallength = fixed_div(centerxfrac, finetangent(FINEANGLES / 4 + FIELDOFVIEW / 2));
    let mut viewangletox = vec![0i32; FINEANGLES / 2];
    for (i, v) in viewangletox.iter_mut().enumerate() {
        let ft = finetangent(i);
        let t = if ft > FRACUNIT * 2 {
            -1
        } else if ft < -FRACUNIT * 2 {
            viewwidth + 1
        } else {
            let t = fixed_mul(ft, focallength);
            let t = (centerxfrac - t + FRACUNIT - 1) >> FRACBITS;
            t.clamp(-1, viewwidth + 1)
        };
        *v = t;
    }
    let mut xtoviewangle = vec![0u32; viewwidth as usize + 1];
    for x in 0..=viewwidth {
        let mut i = 0;
        while viewangletox[i] > x {
            i += 1;
        }
        xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
    }
    for v in viewangletox.iter_mut() {
        if *v == -1 {
            *v = 0;
        } else if *v == viewwidth + 1 {
            *v = viewwidth;
        }
    }
    Mapping { viewwidth, viewangletox, clipangle: xtoviewangle[0] }
}

impl<'a> Walker<'a> {
    fn point_to_angle(&self, x: Fixed, y: Fixed) -> Angle {
        point_to_angle2(self.viewx, self.viewy, x, y)
    }

    fn store(&mut self, start: i32, stop: i32) {
        if start > stop {
            return;
        }
        if self.drawsegs >= MAXDRAWSEGS {
            return;
        }
        self.drawsegs += 1;
        self.mapped.push(self.curline);
    }

    fn clip_solid(&mut self, first: i32, last: i32) {
        let mut start = 0;
        while self.solid[start].last < first - 1 {
            start += 1;
        }
        if first < self.solid[start].first {
            if last < self.solid[start].first - 1 {
                self.store(first, last);
                self.solid.insert(start, ClipRange { first, last });
                return;
            }
            let sf = self.solid[start].first;
            self.store(first, sf - 1);
            self.solid[start].first = first;
        }
        if last <= self.solid[start].last {
            return;
        }
        let mut next = start;
        while last >= self.solid[next + 1].first - 1 {
            let (a, b) = (self.solid[next].last + 1, self.solid[next + 1].first - 1);
            self.store(a, b);
            next += 1;
            if last <= self.solid[next].last {
                self.solid[start].last = self.solid[next].last;
                self.solid.drain(start + 1..=next);
                return;
            }
        }
        let a = self.solid[next].last + 1;
        self.store(a, last);
        self.solid[start].last = last;
        if next != start {
            self.solid.drain(start + 1..=next);
        }
    }

    fn clip_pass(&mut self, first: i32, last: i32) {
        let mut start = 0;
        while self.solid[start].last < first - 1 {
            start += 1;
        }
        if first < self.solid[start].first {
            if last < self.solid[start].first - 1 {
                self.store(first, last);
                return;
            }
            let sf = self.solid[start].first;
            self.store(first, sf - 1);
        }
        if last <= self.solid[start].last {
            return;
        }
        while last >= self.solid[start + 1].first - 1 {
            let (a, b) = (self.solid[start].last + 1, self.solid[start + 1].first - 1);
            self.store(a, b);
            start += 1;
            if last <= self.solid[start].last {
                return;
            }
        }
        let a = self.solid[start].last + 1;
        self.store(a, last);
    }

    fn add_line(&mut self, segi: usize, frontsector: usize) {
        let seg = self.lv.segs[segi];
        self.curline = seg.linedef;
        let v1 = self.lv.vertexes[seg.v1];
        let v2 = self.lv.vertexes[seg.v2];
        let mut angle1 = self.point_to_angle(v1.x, v1.y);
        let mut angle2 = self.point_to_angle(v2.x, v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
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
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let x1 = self.viewangletox[a1 & (FINEANGLES / 2 - 1)];
        let x2 = self.viewangletox[a2 & (FINEANGLES / 2 - 1)];
        if x1 == x2 {
            return;
        }
        let Some(back) = seg.backsector else {
            self.clip_solid(x1, x2 - 1);
            return;
        };
        let f = &self.lv.sectors[frontsector];
        let b = &self.lv.sectors[back];
        if b.ceilingheight <= f.floorheight || b.floorheight >= f.ceilingheight {
            self.clip_solid(x1, x2 - 1);
            return;
        }
        if b.ceilingheight != f.ceilingheight || b.floorheight != f.floorheight {
            self.clip_pass(x1, x2 - 1);
            return;
        }
        if b.ceilingpic == f.ceilingpic
            && b.floorpic == f.floorpic
            && b.lightlevel == f.lightlevel
            && self.lv.sides[seg.sidedef].midtexture == 0
        {
            return;
        }
        self.clip_pass(x1, x2 - 1);
    }

    fn check_bbox(&self, bsp: &[Fixed; 4]) -> bool {
        let boxx = if self.viewx <= bsp[BOXLEFT] {
            0
        } else if self.viewx < bsp[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= bsp[BOXTOP] {
            0
        } else if self.viewy > bsp[BOXBOTTOM] {
            1
        } else {
            2
        };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 {
            return true;
        }
        let c = CHECKCOORD[boxpos];
        let (x1, y1, x2, y2) = (bsp[c[0]], bsp[c[1]], bsp[c[2]], bsp[c[3]]);
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.viewangle);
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
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let sx1 = self.viewangletox[a1 & (FINEANGLES / 2 - 1)];
        let mut sx2 = self.viewangletox[a2 & (FINEANGLES / 2 - 1)];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut start = 0;
        while self.solid[start].last < sx2 {
            start += 1;
        }
        !(sx1 >= self.solid[start].first && sx2 <= self.solid[start].last)
    }

    fn subsector(&mut self, num: usize) {
        let ss = self.lv.subsectors[num];
        for i in 0..ss.numlines {
            self.add_line(ss.firstline + i, ss.sector);
        }
    }

    fn render_node(&mut self, bspnum: u16) {
        if bspnum & NF_SUBSECTOR != 0 {
            if bspnum == 0xffff {
                self.subsector(0);
            } else {
                self.subsector((bspnum & !NF_SUBSECTOR) as usize);
            }
            return;
        }
        let bsp = self.lv.nodes[bspnum as usize];
        let side = point_on_node_side(self.viewx, self.viewy, &bsp);
        self.render_node(bsp.children[side]);
        if self.check_bbox(&bsp.bbox[side ^ 1]) {
            self.render_node(bsp.children[side ^ 1]);
        }
    }
}

/// Cache of the column mapping for the last view width.
static MAPPING: std::sync::Mutex<Option<std::sync::Arc<Mapping>>> = std::sync::Mutex::new(None);

fn mapping_for(viewwidth: i32) -> std::sync::Arc<Mapping> {
    let mut m = MAPPING.lock().unwrap();
    if let Some(mm) = m.as_ref() {
        if mm.viewwidth == viewwidth {
            return mm.clone();
        }
    }
    let mm = std::sync::Arc::new(texture_mapping(viewwidth));
    *m = Some(mm.clone());
    mm
}

/// Marks as seen (ML_MAPPED) every line that view 0 would draw now for the display player.
pub fn mark_seen_lines(game: &mut Game, screenblocks: i32, detail_low: bool) {
    let p = game.displayplayer;
    let Some(mo) = game.players[p].mo else { return };
    if game.level.nodes.is_empty() && game.level.subsectors.is_empty() {
        return;
    }
    let scaled = if screenblocks >= 11 { 320 } else { screenblocks.max(3) * 32 };
    let viewwidth = if detail_low { scaled >> 1 } else { scaled };
    let map = mapping_for(viewwidth);
    let m = game.mo(mo);
    let mut w = Walker {
        lv: &game.level,
        viewx: m.x,
        viewy: m.y,
        viewangle: m.angle,
        clipangle: map.clipangle,
        viewangletox: &map.viewangletox,
        solid: vec![ClipRange { first: -0x7fff_ffff, last: -1 }, ClipRange { first: viewwidth, last: 0x7fff_ffff }],
        drawsegs: 0,
        mapped: Vec::new(),
        curline: 0,
    };
    if w.lv.nodes.is_empty() {
        w.subsector(0);
    } else {
        let root = (w.lv.nodes.len() - 1) as u16;
        w.render_node(root);
    }
    let mapped = std::mem::take(&mut w.mapped);
    for l in mapped {
        game.level.lines[l].flags |= ML_MAPPED;
    }
}
