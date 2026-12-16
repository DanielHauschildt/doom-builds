//! Chapter 10 §3.5 to §3.7: drawing the automap.
use crate::canvas::Canvas;
use crate::tex::Pic;
use doom_core::am::{Am, H, W};
use doom_core::math::*;
use doom_core::*;

type Shape = [[i32; 4]];
const ARROW: [[i32; 4]; 7] = [
    [-1048576, 0, 1198372, 0], [1198372, 0, 599186, 299593], [1198372, 0, 599186, -299593], [-1048576, 0, -1348168, 299593], [-1048576, 0, -1348168, -299593],
    [-748983, 0, -1048576, 299593], [-748983, 0, -1048576, -299593],
];
const CHEAT: [[i32; 4]; 16] = [
    [-1048576, 0, 1198372, 0], [1198372, 0, 599186, 199728], [1198372, 0, 599186, -199728], [-1048576, 0, -1348168, 199728], [-1048576, 0, -1348168, -199728],
    [-748983, 0, -1048576, 199728], [-748983, 0, -1048576, -199728], [-599186, 0, -599186, -199728], [-599186, -199728, -399458, -199728],
    [-399458, -199728, -399458, 299593], [-199728, 0, -199728, -199728], [-199728, -199728, 0, -199728], [0, -199728, 0, 299593],
    [199728, 299593, 199728, -171196], [199728, -171196, 237177, -208645], [237177, -208645, 319565, -171196],
];
const THING: [[i32; 4]; 3] = [[-524288, -734000, 1048576, 0], [1048576, 0, -524288, 734000], [-524288, 734000, -524288, -734000]];

fn line(am: &Am, c: &mut Canvas, l: [i32; 4], color: u8) {
    let [ax, ay, bx, by] = l;
    let (x2, y2) = (am.x.wrapping_add(am.w), am.y.wrapping_add(am.h));
    if ay > y2 && by > y2 || ay < am.y && by < am.y || ax < am.x && bx < am.x || ax > x2 && bx > x2 {
        return;
    }
    let col = |x: i32| am.px(x.wrapping_sub(am.x)) as i64;
    let row = |y: i32| H as i64 - am.px(y.wrapping_sub(am.y)) as i64;
    let (w, h) = (W as i64, H as i64);
    let mut p = [(col(ax), row(ay)), (col(bx), row(by))];
    // above, below, right, left
    let code = |q: (i64, i64)| (q.1 < 0) as u8 | ((q.1 >= h) as u8) << 1 | ((q.0 >= w) as u8) << 2 | ((q.0 < 0) as u8) << 3;
    loop {
        let (c1, c2) = (code(p[0]), code(p[1]));
        if c1 & c2 != 0 {
            return;
        }
        if c1 | c2 == 0 {
            break;
        }
        let k = if c1 != 0 { 0 } else { 1 };
        let o = if c1 != 0 { c1 } else { c2 };
        let (f, s) = (p[0], p[1]);
        p[k] = if o & 1 != 0 {
            (f.0 + (s.0 - f.0) * f.1 / (f.1 - s.1), 0)
        } else if o & 2 != 0 {
            (f.0 + (s.0 - f.0) * (f.1 - h) / (f.1 - s.1), h - 1)
        } else if o & 4 != 0 {
            (w - 1, f.1 + (s.1 - f.1) * (w - 1 - f.0) / (s.0 - f.0))
        } else {
            (0, f.1 + (s.1 - f.1) * (-f.0) / (s.0 - f.0))
        };
    }
    let (mut x, mut y) = (p[0].0 as i32, p[0].1 as i32);
    let (ex, ey) = (p[1].0 as i32, p[1].1 as i32);
    let (a, b) = (2 * (ex - x).abs(), 2 * (ey - y).abs());
    let (sx, sy) = (if ex < x { -1 } else { 1 }, if ey < y { -1 } else { 1 });
    if a > b {
        let mut d = b - a / 2;
        loop {
            c.put(x, y, color);
            if x == ex {
                return;
            }
            if d >= 0 {
                y += sy;
                d -= a;
            }
            x += sx;
            d += b;
        }
    } else {
        let mut d = a - b / 2;
        loop {
            c.put(x, y, color);
            if y == ey {
                return;
            }
            if d >= 0 {
                x += sx;
                d -= b;
            }
            y += sy;
            d += a;
        }
    }
}
fn shape(am: &Am, c: &mut Canvas, s: &Shape, a: u32, x: i32, y: i32, color: u8) {
    let turn = |px: i32, py: i32| {
        if a == 0 {
            (px, py)
        } else {
            (fmul(px, cosine(a)).wrapping_sub(fmul(py, sine(a))), fmul(px, sine(a)).wrapping_add(fmul(py, cosine(a))))
        }
    };
    for l in s {
        let (p, q) = (turn(l[0], l[1]), turn(l[2], l[3]));
        line(am, c, [p.0.wrapping_add(x), p.1.wrapping_add(y), q.0.wrapping_add(x), q.1.wrapping_add(y)], color);
    }
}
pub fn draw(g: &Game, c: &mut Canvas) {
    let am = &g.am;
    for y in 0..H {
        for x in 0..W {
            c.put(x, y, 0);
        }
    }
    if am.grid {
        let step = 128 * U;
        let first = |edge: i32, org: i32| {
            let r = edge.wrapping_sub(org) % step;
            if r != 0 { edge.wrapping_add(step - r) } else { edge }
        };
        let (x2, y2) = (am.x.wrapping_add(am.w), am.y.wrapping_add(am.h));
        let mut x = first(am.x, g.bmorgx);
        while x < x2 {
            line(am, c, [x, am.y, x, y2], 104);
            x += step;
        }
        let mut y = first(am.y, g.bmorgy);
        while y < y2 {
            line(am, c, [am.x, y, x2, y], 104);
            y += step;
        }
    }
    let me = &g.players[am.player];
    for l in &g.lines {
        let pts = [g.verts[l.v1 as usize], g.verts[l.v2 as usize]];
        let seen = l.flags & ML_MAPPED != 0;
        let color = if am.cheat == 0 && l.flags & ML_DONTDRAW != 0 {
            continue;
        } else if am.cheat == 0 && !seen {
            if me.powers[PW_MAP] == 0 {
                continue;
            }
            99
        } else if l.back < 0 {
            176
        } else {
            let (f, b) = (&g.sectors[l.front as usize], &g.sectors[l.back as usize]);
            if l.special == 39 {
                184
            } else if l.flags & ML_SECRET != 0 {
                176
            } else if f.floor != b.floor {
                64
            } else if f.ceil != b.ceil {
                231
            } else if am.cheat != 0 {
                96
            } else {
                continue;
            }
        };
        line(am, c, [pts[0].x, pts[0].y, pts[1].x, pts[1].y], color);
    }
    let arrow = |c: &mut Canvas, i: usize, s: &Shape, color: u8| {
        let m = g.players[i].mo;
        if g.obj.valid(m) {
            let o = &g.obj[m];
            shape(am, c, s, o.angle, o.x, o.y, color);
        }
    };
    if !g.netgame {
        if am.cheat != 0 { arrow(c, am.player, &CHEAT, 209) } else { arrow(c, am.player, &ARROW, 209) }
    } else {
        for i in 0..4 {
            if !g.ingame[i] || (g.deathmatch != 0 && !g.demo.single && i != am.player) {
                continue;
            }
            let color = if g.players[i].powers[PW_INVIS] != 0 { 246 } else { [112, 96, 64, 176][i] };
            arrow(c, i, &ARROW, color);
        }
    }
    if am.cheat == 2 {
        for s in &g.sectors {
            let mut o = s.things;
            while o != NIL {
                let q = &g.obj[o];
                shape(am, c, &THING, q.angle, q.x, q.y, 112);
                o = q.snext;
            }
        }
    }
    c.put(160, 84, 96);
    for (n, m) in am.marks.iter().enumerate() {
        if let Some((x, y)) = m {
            let (col, row) = (am.px(x.wrapping_sub(am.x)), H - am.px(y.wrapping_sub(am.y)));
            if (0..=315).contains(&col) && (0..=162).contains(&row) {
                let name = format!("AMMNUM{n}");
                let p = Pic::new(g.wad.lump(&name));
                // an unusual offset must not end the game at the edge
                if col - p.left >= 0 && row - p.top >= 0 && col - p.left + p.w <= 320 && row - p.top + p.h <= 200 {
                    c.pic(&g.wad, &name, col, row);
                }
            }
        }
    }
}
