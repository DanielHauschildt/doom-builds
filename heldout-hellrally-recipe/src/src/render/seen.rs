//! The lines that the first-person picture (view 0) would draw at this moment (Views §1, chapter 09 §5.1).
//! Only the walk through the level and the closing of columns are needed for that: nothing is drawn.
use crate::data::tables::TANGENT;
use crate::fixed::*;
use crate::game::level::{point_on_node_side, Level};

const MAX_STRETCHES: usize = 256;

pub struct SeenPass {
    width: usize,
    angletox: Vec<i32>,
    clip: u32,
    closed: Vec<bool>,
    stretches: usize,
    eye: (Fixed, Fixed),
    angle: u32,
    pub lines: Vec<usize>,
}

impl SeenPass {
    pub fn new() -> SeenPass {
        SeenPass { width: 0, angletox: Vec::new(), clip: 0, closed: Vec::new(), stretches: 0, eye: (0, 0), angle: 0, lines: Vec::new() }
    }

    /// chapter 09 §3.1 for a view of `w` columns
    fn set_width(&mut self, w: usize) {
        if self.width == w {
            return;
        }
        self.width = w;
        let c = (w / 2) as i32;
        let f = fixed_div(c << 16, TANGENT[3072]);
        self.angletox = (0..4096)
            .map(|i| {
                let t = TANGENT[i];
                if t > 2 * FRACUNIT {
                    0
                } else if t < -2 * FRACUNIT {
                    w as i32
                } else {
                    (((c << 16).wrapping_sub(fixed_mul(t, f)).wrapping_add(FRACUNIT - 1)) >> 16).clamp(0, w as i32)
                }
            })
            .collect();
        let i = (0..4096).find(|&i| self.angletox[i] <= 0).unwrap_or(4096) as u32;
        self.clip = (i << 19).wrapping_sub(ANG90);
    }

    fn column(&self, a: u32) -> i32 {
        self.angletox[(a.wrapping_add(ANG90) >> 19) as usize]
    }

    /// Fills `lines` with the line numbers that get the flag seen in a picture from (x, y) at `angle`, `w` columns wide.
    pub fn run(&mut self, lv: &Level, x: Fixed, y: Fixed, angle: u32, w: usize) {
        self.set_width(w.max(2));
        self.closed.clear();
        self.closed.resize(self.width, false);
        self.stretches = 0;
        self.eye = (x, y);
        self.angle = angle;
        self.lines.clear();
        if lv.nodes.is_empty() {
            if !lv.subsectors.is_empty() {
                self.subsector(lv, 0);
            }
            return;
        }
        self.node(lv, lv.nodes.len() - 1);
    }

    fn node(&mut self, lv: &Level, n: usize) {
        let node = &lv.nodes[n];
        let side = point_on_node_side(self.eye.0, self.eye.1, node);
        self.child(lv, node.children[side]);
        if self.check_box(&node.bbox[side ^ 1]) {
            self.child(lv, node.children[side ^ 1]);
        }
    }

    fn child(&mut self, lv: &Level, c: u16) {
        if c & 0x8000 != 0 {
            let s = (c & 0x7fff) as usize;
            if s < lv.subsectors.len() {
                self.subsector(lv, s);
            }
        } else if (c as usize) < lv.nodes.len() {
            self.node(lv, c as usize);
        }
    }

    fn rel(&self, x: Fixed, y: Fixed) -> u32 {
        point_to_angle2(self.eye.0, self.eye.1, x, y).wrapping_sub(self.angle)
    }

    /// Clips the angles to the view; the columns from..to (exclusive), or None.
    fn columns(&self, mut l: u32, mut r: u32, span: u32) -> Option<(i32, i32)> {
        let e = self.clip;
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
        let (x1, x2) = (self.column(l), self.column(r));
        if x1 == x2 { None } else { Some((x1, x2)) }
    }

    fn check_box(&self, b: &[Fixed; 4]) -> bool {
        const TOP: usize = 0;
        const BOTTOM: usize = 1;
        const LEFT: usize = 2;
        const RIGHT: usize = 3;
        let (x, y) = self.eye;
        let bx = if x <= b[LEFT] { 0 } else if x < b[RIGHT] { 1 } else { 2 };
        let by = if y >= b[TOP] { 0 } else if y > b[BOTTOM] { 1 } else { 2 };
        let pos = by * 4 + bx;
        if pos == 5 {
            return true;
        }
        const CC: [[usize; 4]; 11] = [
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
        let k = CC[pos];
        let a1 = self.rel(b[k[0]], b[k[1]]);
        let a2 = self.rel(b[k[2]], b[k[3]]);
        let span = a1.wrapping_sub(a2);
        if span >= ANG180 {
            return true;
        }
        match self.columns(a1, a2, span) {
            None => false,
            Some((x1, x2)) => (x1..x2).any(|c| !self.closed[c as usize]),
        }
    }

    fn subsector(&mut self, lv: &Level, s: usize) {
        let ss = &lv.subsectors[s];
        for i in ss.firstline..ss.firstline + ss.numlines {
            if let Some(seg) = lv.segs.get(i) {
                self.seg(lv, seg);
            }
        }
    }

    fn seg(&mut self, lv: &Level, seg: &crate::game::level::Seg) {
        let (v1, v2) = (&lv.vertexes[seg.v1], &lv.vertexes[seg.v2]);
        let b1 = point_to_angle2(self.eye.0, self.eye.1, v1.x, v1.y);
        let b2 = point_to_angle2(self.eye.0, self.eye.1, v2.x, v2.y);
        let span = b1.wrapping_sub(b2);
        if span >= ANG180 {
            return;
        }
        let Some((x1, x2)) = self.columns(b1.wrapping_sub(self.angle), b2.wrapping_sub(self.angle), span) else { return };
        let front = &lv.sectors[seg.frontsector];
        let solid = match seg.backsector {
            None => true,
            Some(b) => {
                let back = &lv.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    true
                } else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    false
                } else if back.ceilingpic != front.ceilingpic
                    || back.floorpic != front.floorpic
                    || back.lightlevel != front.lightlevel
                    || lv.sides[seg.sidedef].midtexture != 0
                {
                    false
                } else {
                    return;
                }
            }
        };
        // stretches: unbroken runs of open columns, left to right
        let mut c = x1;
        while c < x2 {
            if self.closed[c as usize] {
                c += 1;
                continue;
            }
            let start = c;
            while c < x2 && !self.closed[c as usize] {
                c += 1;
            }
            let _ = start;
            if self.stretches < MAX_STRETCHES {
                self.stretches += 1;
                self.lines.push(seg.linedef);
            }
        }
        if solid {
            for c in x1..x2 {
                self.closed[c as usize] = true;
            }
        }
    }
}
