//! Lines the picture of chapter 09 would draw (for the automap's "seen" marks, VARIANT §7.1):
//! the walk through the tree of splits of chapter 09 §5.1 with closed columns and the limit of 256 stretches.
use crate::data::TANGENT;
use crate::fixed::*;
use crate::game::level::{Node, ML_MAPPED, BOXTOP, BOXBOTTOM, BOXLEFT, BOXRIGHT};
use crate::game::maputl::point_on_node_side;
use crate::game::*;

const EDGE: u32 = 0x2008_0000;

struct View<'a> {
    g: &'a Game,
    x: Fixed, y: Fixed, angle: Angle,
    w: i32,
    xt: &'a [i32],
    closed: Vec<bool>,
    stretches: usize,
    marks: Vec<usize>,
}

/// X(i) of chapter 09 §3.1 for a view of `w` columns.
fn angle_to_x(w: i32) -> Vec<i32> {
    let c = w / 2;
    let f = fdiv(c << 16, TANGENT[3072]);
    (0..4096).map(|i| {
        let t = TANGENT[i];
        if t > 131072 { 0 } else if t < -131072 { w } else {
            ((((c as i64) << 16) - fmul(t, f) as i64 + 65535) >> 16).clamp(0, w as i64) as i32
        }
    }).collect()
}

impl<'a> View<'a> {
    fn col(&self, a: Angle) -> i32 { self.xt[(a.wrapping_add(ANG90) >> 19) as usize & 4095] }

    /// Columns of the two ends seen from the eye (steps 1-5); None if not visible.
    fn columns(&self, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed, check_back: bool) -> Option<(i32, i32, bool)> {
        let b = point_to_angle2(self.x, self.y, x1, y1);
        let b2 = point_to_angle2(self.x, self.y, x2, y2);
        let span = b.wrapping_sub(b2);
        if span >= ANG180 { return if check_back { None } else { Some((0, 0, true)) }; }
        let mut l = b.wrapping_sub(self.angle);
        let mut r = b2.wrapping_sub(self.angle);
        let t = l.wrapping_add(EDGE);
        if t > 2 * EDGE {
            if t - 2 * EDGE >= span { return None; }
            l = EDGE;
        }
        let t = EDGE.wrapping_sub(r);
        if t > 2 * EDGE {
            if t - 2 * EDGE >= span { return None; }
            r = EDGE.wrapping_neg();
        }
        let (a, bcol) = (self.col(l), self.col(r));
        if a == bcol { return None; }
        Some((a, bcol, false))
    }

    fn box_visible(&self, bb: &[Fixed; 4]) -> bool {
        let (x, y) = (self.x, self.y);
        let bx = if x <= bb[BOXLEFT] { 0 } else if x < bb[BOXRIGHT] { 1 } else { 2 };
        let by = if y >= bb[BOXTOP] { 0 } else if y > bb[BOXBOTTOM] { 1 } else { 2 };
        let code = by * 3 + bx;
        if code == 4 { return true; }
        let (t, b, l, r) = (bb[BOXTOP], bb[BOXBOTTOM], bb[BOXLEFT], bb[BOXRIGHT]);
        let (p1, p2) = match code {
            0 => ((r, t), (l, b)), 1 => ((r, t), (l, t)), 2 => ((r, b), (l, t)),
            3 => ((l, t), (l, b)), 5 => ((r, b), (r, t)),
            6 => ((l, t), (r, b)), 7 => ((l, b), (r, b)), _ => ((l, b), (r, t)),
        };
        match self.columns(p1.0, p1.1, p2.0, p2.1, false) {
            None => false,
            Some((_, _, true)) => true,
            Some((a, b, _)) => (a..b).any(|c| !self.closed[c as usize]),
        }
    }

    fn seg(&mut self, si: usize) {
        let g = self.g;
        let s = &g.lv.segs[si];
        let Some((x1, x2, _)) = self.columns(s.v1.x, s.v1.y, s.v2.x, s.v2.y, true) else { return };
        let front = &g.lv.sectors[s.frontsector];
        let closes = match s.backsector {
            None | Some(usize::MAX) => true,
            Some(b) => {
                let back = &g.lv.sectors[b];
                back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight
            }
        };
        if !closes {
            let back = &g.lv.sectors[s.backsector.unwrap()];
            let same = back.ceilingheight == front.ceilingheight && back.floorheight == front.floorheight
                && back.ceilingpic == front.ceilingpic && back.floorpic == front.floorpic && back.lightlevel == front.lightlevel
                && g.lv.sides[s.sidedef].midtexture == 0;
            if same { return; }
        }
        // stretches: runs of open columns
        let mut c = x1;
        while c < x2 {
            if self.closed[c as usize] { c += 1; continue; }
            let start = c;
            while c < x2 && !self.closed[c as usize] { c += 1; }
            let _ = start;
            if self.stretches < 256 { self.marks.push(s.linedef); }
            self.stretches += 1;
        }
        if closes { for c in x1..x2 { self.closed[c as usize] = true; } }
    }

    fn walk(&mut self, n: usize) {
        if n & 0x8000 != 0 {
            let ss = if n == 0xffff { 0 } else { n & 0x7fff };
            let sub = &self.g.lv.subsectors[ss];
            for i in sub.firstline..sub.firstline + sub.numlines { self.seg(i); }
            return;
        }
        let node: &Node = &self.g.lv.nodes[n];
        let side = point_on_node_side(self.x, self.y, node) as usize;
        let (c0, c1, bb) = (node.children[side] as usize, node.children[side ^ 1] as usize, node.bbox[side ^ 1]);
        self.walk(c0);
        if self.box_visible(&bb) { self.walk(c1); }
    }
}

/// Marks as seen the lines that the 3D picture would draw now.
pub fn mark_seen(g: &mut Game) {
    let p = g.displayplayer;
    let Some(mo) = g.players[p].mo else { return };
    let size = g.ui.set.screenblocks.clamp(3, 11);
    let v = if size >= 10 { 320 } else { 32 * size };
    let w = if g.ui.set.detaillevel != 0 { v / 2 } else { v };
    thread_local! { static XT: std::cell::RefCell<(i32, Vec<i32>)> = std::cell::RefCell::new((0, Vec::new())); }
    let marks = XT.with(|xt| {
        let mut xt = xt.borrow_mut();
        if xt.0 != w { *xt = (w, angle_to_x(w)); }
        let m = &g.mobjs[mo];
        let mut view = View { g, x: m.x, y: m.y, angle: m.angle, w, xt: &xt.1, closed: vec![false; w as usize], stretches: 0, marks: Vec::new() };
        let root = if g.lv.nodes.is_empty() { 0xffff } else { g.lv.nodes.len() - 1 };
        view.walk(root);
        view.marks
    });
    for l in marks { g.lv.lines[l].flags |= ML_MAPPED; }
}
