//! The outlines of the subsectors, worked out from the splits, which the map file doesn't contain.
use crate::game::*;

pub type Poly = Vec<(f64, f64)>;

/// Keeps the part of an outline to the right of a line, or within `slack` units of it.
fn cut(p: &Poly, x: f64, y: f64, dx: f64, dy: f64, slack: f64) -> Poly {
    let len = (dx * dx + dy * dy).sqrt().max(1e-9);
    let d = |q: &(f64, f64)| ((q.0 - x) * dy - (q.1 - y) * dx) / len + slack;
    let mut out = Vec::with_capacity(p.len() + 1);
    for i in 0..p.len() {
        let (a, b) = (&p[i], &p[(i + 1) % p.len()]);
        let (da, db) = (d(a), d(b));
        if da >= 0.0 {
            out.push(*a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            let t = da / (da - db);
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    out
}

pub fn outlines(g: &Game) -> Vec<Poly> {
    let f = |v: i32| v as f64 / 65536.0;
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for l in &g.lines {
        for (x, y) in [(f(l.x1), f(l.y1)), (f(l.x2), f(l.y2))] {
            b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
        }
    }
    let all = vec![(b[0] - 8.0, b[1] - 8.0), (b[0] - 8.0, b[3] + 8.0), (b[2] + 8.0, b[3] + 8.0), (b[2] + 8.0, b[1] - 8.0)];
    let mut out = vec![vec![]; g.ssecs.len()];
    let mut todo = vec![(if g.nodes.is_empty() { 0x8000 } else { g.nodes.len() as u16 - 1 }, all)];
    while let Some((c, p)) = todo.pop() {
        if p.len() < 3 {
            continue;
        }
        if c & 0x8000 != 0 {
            let i = (c & 0x7FFF) as usize;
            let s = g.ssecs[i];
            let mut p = p;
            for q in &g.segs[s.first..s.first + s.count] {
                let (dx, dy) = (f(q.x2) - f(q.x1), f(q.y2) - f(q.y1));
                // the points of wall pieces are rounded to whole units, so take the line of the map where it is at hand
                let l = &g.lines[q.line];
                let (lx, ly) = (f(l.dx), f(l.dy));
                let s = if lx * dx + ly * dy >= 0.0 { 1.0 } else { -1.0 };
                p = cut(&p, f(l.x1), f(l.y1), lx * s, ly * s, 0.0);
            }
            out[i] = p;
        } else {
            let n = g.nodes[c as usize];
            let (x, y, dx, dy) = (f(n.x), f(n.y), f(n.dx), f(n.dy));
            todo.push((n.child[0], cut(&p, x, y, dx, dy, 0.0)));
            todo.push((n.child[1], cut(&p, x, y, -dx, -dy, 0.0)));
        }
    }
    out
}
