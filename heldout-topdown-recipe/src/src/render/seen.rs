//! Marks the lines that view 0 would draw as seen for the automap (Views §1, chapter 09 §5.1, §15).
use crate::game::fixed::*;
use crate::game::level::*;

pub const ML_MAPPED: i16 = 256;

pub struct Seen {
    w: usize,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<Angle>,
    clipangle: Angle,
    closed: Vec<bool>,
    stretches: usize,
    vx: Fixed,
    vy: Fixed,
    va: Angle,
}

impl Seen {
    /// `w` is the number of view columns (chapter 09 §2).
    pub fn new(w: usize) -> Seen {
        let c = (w / 2) as i32;
        let f = fixed_div(c << 16, finetangent(3072));
        let mut viewangletox = vec![0i32; 4096];
        for i in 0..4096 {
            let t = finetangent(i as i64);
            viewangletox[i] = if t > FRACUNIT * 2 {
                0
            } else if t < -FRACUNIT * 2 {
                w as i32
            } else {
                let v = ((c as i64) * 65536 - fixed_mul(t, f) as i64 + 65535) >> 16;
                v.clamp(0, w as i64) as i32
            };
        }
        let mut xtoviewangle = vec![0 as Angle; w + 1];
        for x in 0..=w {
            let mut i = 0;
            while i < 4096 && viewangletox[i] > x as i32 {
                i += 1;
            }
            xtoviewangle[x] = ((i as u32) << 19).wrapping_sub(ANG90);
        }
        let clipangle = xtoviewangle[0];
        Seen { w, viewangletox, xtoviewangle, clipangle, closed: vec![false; w], stretches: 0, vx: 0, vy: 0, va: 0 }
    }

    fn angle_to_x(&self, a: Angle) -> i32 {
        self.viewangletox[(a.wrapping_add(ANG90) >> 19) as usize & 4095]
    }

    /// Columns [x1, x2) of the segment from p1 to p2, or None.
    fn columns(&self, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Option<(i32, i32)> {
        let a1 = point_to_angle2(self.vx, self.vy, x1, y1);
        let a2 = point_to_angle2(self.vx, self.vy, x2, y2);
        let span = a1.wrapping_sub(a2);
        if span >= ANG180 {
            return None;
        }
        let mut l = a1.wrapping_sub(self.va);
        let mut r = a2.wrapping_sub(self.va);
        let e = self.clipangle;
        let t = l.wrapping_add(e);
        if t > e.wrapping_mul(2) {
            if t.wrapping_sub(e.wrapping_mul(2)) >= span {
                return None;
            }
            l = e;
        }
        let t = e.wrapping_sub(r);
        if t > e.wrapping_mul(2) {
            if t.wrapping_sub(e.wrapping_mul(2)) >= span {
                return None;
            }
            r = e.wrapping_neg();
        }
        let xa = self.angle_to_x(l);
        let xb = self.angle_to_x(r);
        if xa == xb {
            return None;
        }
        Some((xa, xb))
    }

    fn box_visible(&self, bbox: &[Fixed; 4]) -> bool {
        let (vx, vy) = (self.vx, self.vy);
        let boxx = if vx <= bbox[BOXLEFT] {
            0
        } else if vx < bbox[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if vy >= bbox[BOXTOP] {
            0
        } else if vy > bbox[BOXBOTTOM] {
            1
        } else {
            2
        };
        let pos = boxy * 4 + boxx;
        if pos == 5 {
            return true;
        }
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
        let c = CHECK[pos];
        let (x1, y1, x2, y2) = (bbox[c[0]], bbox[c[1]], bbox[c[2]], bbox[c[3]]);
        let a1 = point_to_angle2(vx, vy, x1, y1).wrapping_sub(self.va);
        let a2 = point_to_angle2(vx, vy, x2, y2).wrapping_sub(self.va);
        let span = a1.wrapping_sub(a2);
        if span >= ANG180 {
            return true;
        }
        let e = self.clipangle;
        let mut l = a1;
        let mut r = a2;
        let t = l.wrapping_add(e);
        if t > e.wrapping_mul(2) {
            if t.wrapping_sub(e.wrapping_mul(2)) >= span {
                return false;
            }
            l = e;
        }
        let t = e.wrapping_sub(r);
        if t > e.wrapping_mul(2) {
            if t.wrapping_sub(e.wrapping_mul(2)) >= span {
                return false;
            }
            r = e.wrapping_neg();
        }
        let sx1 = self.angle_to_x(l);
        let mut sx2 = self.angle_to_x(r);
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        (sx1.max(0)..=sx2.min(self.w as i32 - 1)).any(|x| !self.closed[x as usize])
    }

    fn subsector(&mut self, map: &mut MapData, ss: usize) {
        let s = &map.subsectors[ss];
        let (first, n, fsec) = (s.firstline, s.numlines, s.sector);
        for k in first..first + n {
            let seg = map.segs[k].clone();
            let v1 = &map.vertexes[seg.v1];
            let v2 = &map.vertexes[seg.v2];
            let Some((x1, x2)) = self.columns(v1.x, v1.y, v2.x, v2.y) else { continue };
            let front = &map.sectors[fsec];
            let back = match seg.backsector {
                SegBack::Sector(b) => Some(&map.sectors[b]),
                _ => None,
            };
            let (solid, draw) = match back {
                None => (true, true),
                Some(back) => {
                    if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                        (true, true)
                    } else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                        (false, true)
                    } else if back.ceilingpic != front.ceilingpic
                        || back.floorpic != front.floorpic
                        || back.lightlevel != front.lightlevel
                        || map.sides[seg.side].midtexture != 0
                    {
                        (false, true)
                    } else {
                        (false, false)
                    }
                }
            };
            if !draw {
                continue;
            }
            // stretches: runs of open columns
            let mut x = x1.max(0);
            let end = x2.min(self.w as i32);
            while x < end {
                if self.closed[x as usize] {
                    x += 1;
                    continue;
                }
                while x < end && !self.closed[x as usize] {
                    x += 1;
                }
                if self.stretches < 256 {
                    map.lines[seg.linedef].flags |= ML_MAPPED;
                }
                self.stretches += 1;
            }
            if solid {
                for c in x1.max(0)..end {
                    self.closed[c as usize] = true;
                }
            }
        }
    }

    fn node(&mut self, map: &mut MapData, bspnum: u16) {
        if bspnum & NF_SUBSECTOR != 0 {
            let ss = if bspnum == 0xffff { 0 } else { (bspnum & !NF_SUBSECTOR) as usize };
            self.subsector(map, ss);
            return;
        }
        let node = map.nodes[bspnum as usize].clone();
        let side = node_point_on_side(self.vx, self.vy, &node);
        self.node(map, node.children[side]);
        if self.box_visible(&node.bbox[side ^ 1]) {
            self.node(map, node.children[side ^ 1]);
        }
    }

    /// Marks the lines seen from the eye (x, y) looking along `angle`.
    pub fn mark(&mut self, map: &mut MapData, x: Fixed, y: Fixed, angle: Angle) {
        self.vx = x;
        self.vy = y;
        self.va = angle;
        self.stretches = 0;
        self.closed.iter_mut().for_each(|c| *c = false);
        if map.nodes.is_empty() {
            if !map.subsectors.is_empty() {
                self.subsector(map, 0);
            }
            return;
        }
        let root = (map.nodes.len() - 1) as u16;
        self.node(map, root);
    }
}

