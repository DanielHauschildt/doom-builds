//! Drawing of the automap (chapter 10 §3.5 to §3.7, VARIANT §3.2).
use crate::draw::video::{Screen, SCREENWIDTH};
use crate::game::defs::*;
use crate::game::fixed::*;
use crate::game::level::{ML_DONTDRAW, ML_MAPPED, ML_SECRET};
use crate::game::ui::automap::{Automap, F_H, F_W};
use crate::game::Game;

type Pt = (Fixed, Fixed);

const PLAYER_ARROW: [(Pt, Pt); 7] = [
    ((-1048576, 0), (1198372, 0)),
    ((1198372, 0), (599186, 299593)),
    ((1198372, 0), (599186, -299593)),
    ((-1048576, 0), (-1348168, 299593)),
    ((-1048576, 0), (-1348168, -299593)),
    ((-748983, 0), (-1048576, 299593)),
    ((-748983, 0), (-1048576, -299593)),
];

const CHEAT_PLAYER_ARROW: [(Pt, Pt); 16] = [
    ((-1048576, 0), (1198372, 0)),
    ((1198372, 0), (599186, 199728)),
    ((1198372, 0), (599186, -199728)),
    ((-1048576, 0), (-1348168, 199728)),
    ((-1048576, 0), (-1348168, -199728)),
    ((-748983, 0), (-1048576, 199728)),
    ((-748983, 0), (-1048576, -199728)),
    ((-599186, 0), (-599186, -199728)),
    ((-599186, -199728), (-399458, -199728)),
    ((-399458, -199728), (-399458, 299593)),
    ((-199728, 0), (-199728, -199728)),
    ((-199728, -199728), (0, -199728)),
    ((0, -199728), (0, 299593)),
    ((199728, 299593), (199728, -171196)),
    ((199728, -171196), (237177, -208645)),
    ((237177, -208645), (319565, -171196)),
];

const THINTRIANGLE: [(Pt, Pt); 3] = [
    ((-524288, -734000), (1048576, 0)),
    ((1048576, 0), (-524288, 734000)),
    ((-524288, 734000), (-524288, -734000)),
];

const TOP: i32 = 1;
const BOTTOM: i32 = 2;
const LEFT: i32 = 4;
const RIGHT: i32 = 8;

fn outcode(x: i32, y: i32) -> i32 {
    let mut oc = 0;
    if y < 0 {
        oc |= TOP;
    } else if y >= F_H {
        oc |= BOTTOM;
    }
    if x < 0 {
        oc |= LEFT;
    } else if x >= F_W {
        oc |= RIGHT;
    }
    oc
}

/// AM_clipMline: returns the line in pixels, or None if not drawn.
fn clip(am: &Automap, a: Pt, b: Pt) -> Option<((i32, i32), (i32, i32))> {
    let mut oc1 = 0;
    let mut oc2 = 0;
    if a.1 > am.m_y2 {
        oc1 = TOP;
    } else if a.1 < am.m_y {
        oc1 = BOTTOM;
    }
    if b.1 > am.m_y2 {
        oc2 = TOP;
    } else if b.1 < am.m_y {
        oc2 = BOTTOM;
    }
    if oc1 & oc2 != 0 {
        return None;
    }
    if a.0 < am.m_x {
        oc1 |= LEFT;
    } else if a.0 > am.m_x2 {
        oc1 |= RIGHT;
    }
    if b.0 < am.m_x {
        oc2 |= LEFT;
    } else if b.0 > am.m_x2 {
        oc2 |= RIGHT;
    }
    if oc1 & oc2 != 0 {
        return None;
    }
    let mut fa = (am.cxmtof(a.0), am.cymtof(a.1));
    let mut fb = (am.cxmtof(b.0), am.cymtof(b.1));
    oc1 = outcode(fa.0, fa.1);
    oc2 = outcode(fb.0, fb.1);
    if oc1 & oc2 != 0 {
        return None;
    }
    while oc1 | oc2 != 0 {
        let outside = if oc1 != 0 { oc1 } else { oc2 };
        let div = |n: i32, d: i32| if d == 0 { 0 } else { n.wrapping_div(d) };
        let tmp = if outside & TOP != 0 {
            let dy = fa.1.wrapping_sub(fb.1);
            let dx = fb.0.wrapping_sub(fa.0);
            (fa.0.wrapping_add(div(dx.wrapping_mul(fa.1), dy)), 0)
        } else if outside & BOTTOM != 0 {
            let dy = fa.1.wrapping_sub(fb.1);
            let dx = fb.0.wrapping_sub(fa.0);
            (fa.0.wrapping_add(div(dx.wrapping_mul(fa.1.wrapping_sub(F_H)), dy)), F_H - 1)
        } else if outside & RIGHT != 0 {
            let dy = fb.1.wrapping_sub(fa.1);
            let dx = fb.0.wrapping_sub(fa.0);
            (F_W - 1, fa.1.wrapping_add(div(dy.wrapping_mul(F_W - 1 - fa.0), dx)))
        } else {
            let dy = fb.1.wrapping_sub(fa.1);
            let dx = fb.0.wrapping_sub(fa.0);
            (0, fa.1.wrapping_add(div(dy.wrapping_mul(fa.0.wrapping_neg()), dx)))
        };
        if outside == oc1 {
            fa = tmp;
            oc1 = outcode(fa.0, fa.1);
        } else {
            fb = tmp;
            oc2 = outcode(fb.0, fb.1);
        }
        if oc1 & oc2 != 0 {
            return None;
        }
    }
    Some((fa, fb))
}

fn putdot(scr: &mut Screen, x: i32, y: i32, c: u8) {
    if (0..F_W).contains(&x) && (0..F_H).contains(&y) {
        scr.pixels[y as usize * SCREENWIDTH + x as usize] = c;
    }
}

/// AM_drawFline.
fn draw_fline(scr: &mut Screen, a: (i32, i32), b: (i32, i32), c: u8) {
    if a.0 < 0 || a.0 >= F_W || a.1 < 0 || a.1 >= F_H || b.0 < 0 || b.0 >= F_W || b.1 < 0 || b.1 >= F_H {
        return;
    }
    let dx = b.0 - a.0;
    let ax = 2 * dx.abs();
    let sx = if dx < 0 { -1 } else { 1 };
    let dy = b.1 - a.1;
    let ay = 2 * dy.abs();
    let sy = if dy < 0 { -1 } else { 1 };
    let (mut x, mut y) = a;
    if ax > ay {
        let mut d = ay - ax / 2;
        loop {
            putdot(scr, x, y, c);
            if x == b.0 {
                return;
            }
            if d >= 0 {
                y += sy;
                d -= ax;
            }
            x += sx;
            d += ay;
        }
    } else {
        let mut d = ax - ay / 2;
        loop {
            putdot(scr, x, y, c);
            if y == b.1 {
                return;
            }
            if d >= 0 {
                x += sx;
                d -= ay;
            }
            y += sy;
            d += ax;
        }
    }
}

fn draw_mline(am: &Automap, scr: &mut Screen, a: Pt, b: Pt, c: u8) {
    if let Some((fa, fb)) = clip(am, a, b) {
        draw_fline(scr, fa, fb, c);
    }
}

fn rotate(p: Pt, angle: Angle) -> Pt {
    let i = (angle >> ANGLETOFINESHIFT) as usize;
    let (s, c) = (finesine(i), finecosine(i));
    let x = fixed_mul(p.0, c).wrapping_sub(fixed_mul(p.1, s));
    let y = fixed_mul(p.0, s).wrapping_add(fixed_mul(p.1, c));
    (x, y)
}

fn draw_line_character(am: &Automap, scr: &mut Screen, shape: &[(Pt, Pt)], angle: Angle, c: u8, x: Fixed, y: Fixed) {
    for &(a, b) in shape {
        let (mut a, mut b) = (a, b);
        if angle != 0 {
            a = rotate(a, angle);
            b = rotate(b, angle);
        }
        let a = (a.0.wrapping_add(x), a.1.wrapping_add(y));
        let b = (b.0.wrapping_add(x), b.1.wrapping_add(y));
        draw_mline(am, scr, a, b, c);
    }
}

/// AM_Drawer.
pub fn draw(g: &Game, scr: &mut Screen) {
    let am = &g.ui.am;
    // 1. background
    for p in scr.pixels[..(F_W * F_H) as usize].iter_mut() {
        *p = 0;
    }
    // 2. grid
    if am.grid {
        let unit = 128 << FRACBITS;
        let mut start = am.m_x;
        let r = start.wrapping_sub(g.lvl.bmaporgx) % unit;
        if r != 0 {
            start = start.wrapping_add(unit - r);
        }
        let end = am.m_x.wrapping_add(am.m_w);
        let mut x = start;
        while x < end {
            draw_mline(am, scr, (x, am.m_y), (x, am.m_y.wrapping_add(am.m_h)), 104);
            x = x.wrapping_add(unit);
            if x < start {
                break;
            }
        }
        let mut start = am.m_y;
        let r = start.wrapping_sub(g.lvl.bmaporgy) % unit;
        if r != 0 {
            start = start.wrapping_add(unit - r);
        }
        let end = am.m_y.wrapping_add(am.m_h);
        let mut y = start;
        while y < end {
            draw_mline(am, scr, (am.m_x, y), (am.m_x.wrapping_add(am.m_w), y), 104);
            y = y.wrapping_add(unit);
            if y < start {
                break;
            }
        }
    }
    // 3. lines
    let plr = &g.players[am.plr];
    let cheating = am.cheating != 0;
    for l in &g.lvl.lines {
        let v1 = &g.lvl.vertexes[l.v1];
        let v2 = &g.lvl.vertexes[l.v2];
        let (a, b) = ((v1.x, v1.y), (v2.x, v2.y));
        let color = if !cheating && l.flags & ML_DONTDRAW != 0 {
            None
        } else if !cheating && l.flags & ML_MAPPED == 0 {
            if plr.powers[PW_ALLMAP] != 0 {
                Some(99)
            } else {
                None
            }
        } else {
            match l.backsector {
                None => Some(176),
                Some(bs) => {
                    let fs = &g.lvl.sectors[l.frontsector];
                    let bs = &g.lvl.sectors[bs];
                    if l.special == 39 {
                        Some(184)
                    } else if l.flags & ML_SECRET != 0 {
                        Some(176)
                    } else if bs.floorheight != fs.floorheight {
                        Some(64)
                    } else if bs.ceilingheight != fs.ceilingheight {
                        Some(231)
                    } else if cheating {
                        Some(96)
                    } else {
                        None
                    }
                }
            }
        };
        if let Some(c) = color {
            draw_mline(am, scr, a, b, c);
        }
    }
    // 4. players
    if !g.netgame {
        if let Some(mo) = plr.mo {
            let m = &g.mobjs[mo];
            if cheating {
                draw_line_character(am, scr, &CHEAT_PLAYER_ARROW, m.angle, 209, m.x, m.y);
            } else {
                draw_line_character(am, scr, &PLAYER_ARROW, m.angle, 209, m.x, m.y);
            }
        }
    } else {
        const COLORS: [u8; 4] = [112, 96, 64, 176];
        for i in 0..MAXPLAYERS {
            let p = &g.players[i];
            if g.deathmatch != 0 && !g.singledemo && i != am.plr {
                continue;
            }
            if !g.playeringame[i] {
                continue;
            }
            let c = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { COLORS[i] };
            if let Some(mo) = p.mo {
                let m = &g.mobjs[mo];
                draw_line_character(am, scr, &PLAYER_ARROW, m.angle, c, m.x, m.y);
            }
        }
    }
    // 5. things
    if am.cheating == 2 {
        for s in g.lvl.sectors.iter().take(g.lvl.numsectors) {
            let mut t = s.thinglist;
            while let Some(id) = t {
                let m = &g.mobjs[id];
                draw_line_character(am, scr, &THINTRIANGLE, m.angle, 112, m.x, m.y);
                t = m.snext;
            }
        }
    }
    // the ghost (VARIANT §3.2)
    if let Some(gh) = g.sr_ghost() {
        draw_line_character(am, scr, &PLAYER_ARROW, gh.angle, 96, gh.x, gh.y);
    }
    // 6. crosshair
    scr.pixels[((F_W * (F_H + 1)) / 2) as usize] = 96;
    // 7. marks
    for (i, &(mx, my)) in am.markpoints.iter().enumerate() {
        if mx != -1 {
            let fx = am.cxmtof(mx);
            let fy = am.cymtof(my);
            if fx >= 0 && fx <= F_W - 5 && fy >= 0 && fy <= F_H - 6 {
                super::draw_named(g, scr, fx, fy, &format!("AMMNUM{}", i));
            }
        }
    }
}
