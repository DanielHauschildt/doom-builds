// Automap (chapter 10 §3).
use crate::defs::*;
use crate::fixed::*;
use crate::game::G;
use crate::input::*;
use crate::render::Rend;

const FW: i32 = 320;
const FH: i32 = 168;
const M_ZOOMIN: i32 = 66846;
const M_ZOOMOUT: i32 = 64250;

type L = ((i32, i32), (i32, i32));
const ARROW: [L; 7] = [
    ((-1048576, 0), (1198372, 0)),
    ((1198372, 0), (599186, 299593)),
    ((1198372, 0), (599186, -299593)),
    ((-1048576, 0), (-1348168, 299593)),
    ((-1048576, 0), (-1348168, -299593)),
    ((-748983, 0), (-1048576, 299593)),
    ((-748983, 0), (-1048576, -299593)),
];
const CHEAT_ARROW: [L; 16] = [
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
const THING: [L; 3] = [((-524288, -734000), (1048576, 0)), ((1048576, 0), (-524288, 734000)), ((-524288, 734000), (-524288, -734000))];

pub struct AmState {
    lastlevel: i32,
    lastepisode: i32,
    m_x: Fixed,
    m_y: Fixed,
    m_w: Fixed,
    m_h: Fixed,
    m_x2: Fixed,
    m_y2: Fixed,
    old: (Fixed, Fixed, Fixed, Fixed),
    min_x: Fixed,
    min_y: Fixed,
    max_x: Fixed,
    max_y: Fixed,
    scale_mtof: Fixed,
    scale_ftom: Fixed,
    min_scale: Fixed,
    max_scale: Fixed,
    mtof_zoommul: Fixed,
    ftom_zoommul: Fixed,
    paninc: (Fixed, Fixed),
    oldloc_x: Fixed,
    oldloc_y: Fixed,
    pub follow: bool,
    pub grid: bool,
    pub cheating: i32,
    bigstate: bool,
    marks: [(Fixed, Fixed); 10],
    markpointnum: usize,
}

impl AmState {
    pub fn new() -> Self {
        AmState {
            lastlevel: -1,
            lastepisode: -1,
            m_x: 0,
            m_y: 0,
            m_w: 0,
            m_h: 0,
            m_x2: 0,
            m_y2: 0,
            old: (0, 0, 0, 0),
            min_x: 0,
            min_y: 0,
            max_x: 0,
            max_y: 0,
            scale_mtof: 0,
            scale_ftom: 0,
            min_scale: 0,
            max_scale: 0,
            mtof_zoommul: FRACUNIT,
            ftom_zoommul: FRACUNIT,
            paninc: (0, 0),
            oldloc_x: i32::MAX,
            oldloc_y: 0,
            follow: true,
            grid: false,
            cheating: 0,
            bigstate: false,
            marks: [(-1, 0); 10],
            markpointnum: 0,
        }
    }
    fn mtof(&self, x: Fixed) -> i32 {
        fmul(x, self.scale_mtof) >> 16
    }
    fn ftom(&self, x: i32) -> Fixed {
        fmul(x << 16, self.scale_ftom)
    }
    fn cx(&self, x: Fixed) -> i32 {
        self.mtof(x.wrapping_sub(self.m_x))
    }
    fn cy(&self, y: Fixed) -> i32 {
        FH - self.mtof(y.wrapping_sub(self.m_y))
    }
    fn activate_new_scale(&mut self) {
        self.m_x += self.m_w / 2;
        self.m_y += self.m_h / 2;
        self.m_w = self.ftom(FW);
        self.m_h = self.ftom(FH);
        self.m_x -= self.m_w / 2;
        self.m_y -= self.m_h / 2;
        self.m_x2 = self.m_x + self.m_w;
        self.m_y2 = self.m_y + self.m_h;
    }
    fn set_scale(&mut self, s: Fixed) {
        self.scale_mtof = s;
        self.scale_ftom = fdiv(FRACUNIT, s);
        self.activate_new_scale();
    }
    fn change_window_loc(&mut self) {
        if self.paninc != (0, 0) {
            self.follow = false;
            self.oldloc_x = i32::MAX;
        }
        self.m_x += self.paninc.0;
        self.m_y += self.paninc.1;
        if self.m_x + self.m_w / 2 > self.max_x {
            self.m_x = self.max_x - self.m_w / 2;
        } else if self.m_x + self.m_w / 2 < self.min_x {
            self.m_x = self.min_x - self.m_w / 2;
        }
        if self.m_y + self.m_h / 2 > self.max_y {
            self.m_y = self.max_y - self.m_h / 2;
        } else if self.m_y + self.m_h / 2 < self.min_y {
            self.m_y = self.min_y - self.m_h / 2;
        }
        self.m_x2 = self.m_x + self.m_w;
        self.m_y2 = self.m_y + self.m_h;
    }
}

fn shown_player(g: &G) -> usize {
    if g.playeringame[g.consoleplayer] {
        return g.consoleplayer;
    }
    (0..MAXPLAYERS).find(|&i| g.playeringame[i]).unwrap_or(0)
}

pub fn stop(g: &mut G) {
    g.am_stop();
}

fn start(g: &mut G) {
    if g.ui.am.lastlevel != g.gamemap || g.ui.am.lastepisode != g.gameepisode {
        let a = &mut g.ui.am;
        a.marks = [(-1, 0); 10];
        a.markpointnum = 0;
        let (mut nx, mut ny, mut xx, mut xy) = (i32::MAX, i32::MAX, -i32::MAX, -i32::MAX);
        for v in &g.vertexes {
            if v.x < nx {
                nx = v.x;
            } else if v.x > xx {
                xx = v.x;
            }
            if v.y < ny {
                ny = v.y;
            } else if v.y > xy {
                xy = v.y;
            }
        }
        a.min_x = nx;
        a.min_y = ny;
        a.max_x = xx;
        a.max_y = xy;
        let aa = fdiv(FW << 16, xx.wrapping_sub(nx));
        let bb = fdiv(FH << 16, xy.wrapping_sub(ny));
        a.min_scale = aa.min(bb);
        a.max_scale = fdiv(FH << 16, 2 * 16 * FRACUNIT);
        a.scale_mtof = fdiv(a.min_scale, 45875);
        if a.scale_mtof > a.max_scale {
            a.scale_mtof = a.min_scale;
        }
        a.scale_ftom = fdiv(FRACUNIT, a.scale_mtof);
        a.lastlevel = g.gamemap;
        a.lastepisode = g.gameepisode;
    }
    g.automapactive = true;
    let pl = shown_player(g);
    let mo = &g.mobjs[g.players[pl].mo as usize];
    let (px, py) = (mo.x, mo.y);
    let a = &mut g.ui.am;
    a.oldloc_x = i32::MAX;
    a.paninc = (0, 0);
    a.ftom_zoommul = FRACUNIT;
    a.mtof_zoommul = FRACUNIT;
    a.m_w = a.ftom(FW);
    a.m_h = a.ftom(FH);
    a.m_x = px - a.m_w / 2;
    a.m_y = py - a.m_h / 2;
    a.change_window_loc();
    a.old = (a.m_x, a.m_y, a.m_w, a.m_h);
    g.ui.st.firsttime = true;
}

impl G {
    pub fn am_stop(&mut self) {
        if self.automapactive {
            self.ui.st.firsttime = true;
        }
        self.automapactive = false;
    }
    pub fn am_ticker(&mut self) {
        if !self.automapactive {
            return;
        }
        let pl = shown_player(self);
        let mo = &self.mobjs[self.players[pl].mo as usize];
        let (px, py) = (mo.x, mo.y);
        let a = &mut self.ui.am;
        if a.follow && (a.oldloc_x != px || a.oldloc_y != py) {
            a.m_x = a.ftom(a.mtof(px)) - a.m_w / 2;
            a.m_y = a.ftom(a.mtof(py)) - a.m_h / 2;
            a.m_x2 = a.m_x + a.m_w;
            a.m_y2 = a.m_y + a.m_h;
            a.oldloc_x = px;
            a.oldloc_y = py;
        }
        if a.ftom_zoommul != FRACUNIT {
            let s = fmul(a.scale_mtof, a.mtof_zoommul);
            let s = if s < a.min_scale {
                a.min_scale
            } else if s > a.max_scale {
                a.max_scale
            } else {
                s
            };
            a.set_scale(s);
        }
        if a.paninc != (0, 0) {
            a.change_window_loc();
        }
    }
}

pub fn responder(g: &mut G, ev: Event) -> bool {
    if !g.automapactive {
        if let Event::KeyDown(K_TAB) = ev {
            start(g);
            g.viewactive = false;
            return true;
        }
        return false;
    }
    match ev {
        Event::KeyDown(k) => {
            let ch = sc_char(k);
            let a = &mut g.ui.am;
            match k {
                K_RIGHT | K_LEFT | K_UP | K_DOWN if !a.follow => {
                    let d = a.ftom(4);
                    match k {
                        K_RIGHT => a.paninc.0 = d,
                        K_LEFT => a.paninc.0 = -d,
                        K_UP => a.paninc.1 = d,
                        _ => a.paninc.1 = -d,
                    }
                }
                K_RIGHT | K_LEFT | K_UP | K_DOWN => return false,
                K_MINUS => {
                    a.mtof_zoommul = M_ZOOMOUT;
                    a.ftom_zoommul = M_ZOOMIN;
                }
                K_EQUALS => {
                    a.mtof_zoommul = M_ZOOMIN;
                    a.ftom_zoommul = M_ZOOMOUT;
                }
                K_TAB => {
                    a.bigstate = false;
                    g.viewactive = true;
                    g.am_stop();
                }
                _ => match ch {
                    b'0' => {
                        a.bigstate = !a.bigstate;
                        if a.bigstate {
                            a.old = (a.m_x, a.m_y, a.m_w, a.m_h);
                            let s = a.min_scale;
                            a.set_scale(s);
                        } else {
                            a.m_w = a.old.2;
                            a.m_h = a.old.3;
                            if !a.follow {
                                a.m_x = a.old.0;
                                a.m_y = a.old.1;
                            } else {
                                let pl = shown_player(g);
                                let mo = &g.mobjs[g.players[pl].mo as usize];
                                let a = &mut g.ui.am;
                                a.m_x = mo.x - a.m_w / 2;
                                a.m_y = mo.y - a.m_h / 2;
                            }
                            let a = &mut g.ui.am;
                            a.m_x2 = a.m_x + a.m_w;
                            a.m_y2 = a.m_y + a.m_h;
                            a.scale_mtof = fdiv(FW << 16, a.m_w);
                            a.scale_ftom = fdiv(FRACUNIT, a.scale_mtof);
                        }
                    }
                    b'f' => {
                        a.follow = !a.follow;
                        a.oldloc_x = i32::MAX;
                        let t = g.text(if g.ui.am.follow { "follow mode on" } else { "follow mode off" });
                        let cp = g.consoleplayer;
                        g.player_message(cp, &t);
                    }
                    b'g' => {
                        a.grid = !a.grid;
                        let t = g.text(if g.ui.am.grid { "grid on" } else { "grid off" });
                        let cp = g.consoleplayer;
                        g.player_message(cp, &t);
                    }
                    b'm' => {
                        let n = a.markpointnum;
                        a.marks[n] = (a.m_x + a.m_w / 2, a.m_y + a.m_h / 2);
                        a.markpointnum = (n + 1) % 10;
                        let t = format!("{} {}", g.text("marked spot"), n);
                        let cp = g.consoleplayer;
                        g.player_message(cp, &t);
                    }
                    b'c' => {
                        a.marks = [(-1, 0); 10];
                        a.markpointnum = 0;
                        let t = g.text("marks cleared");
                        let cp = g.consoleplayer;
                        g.player_message(cp, &t);
                    }
                    _ => return false,
                },
            }
            true
        }
        Event::KeyUp(k) => {
            let a = &mut g.ui.am;
            match k {
                K_RIGHT | K_LEFT if !a.follow => a.paninc.0 = 0,
                K_UP | K_DOWN if !a.follow => a.paninc.1 = 0,
                K_MINUS | K_EQUALS => {
                    a.mtof_zoommul = FRACUNIT;
                    a.ftom_zoommul = FRACUNIT;
                }
                _ => {}
            }
            false
        }
        _ => false,
    }
}

fn outcode(x: i32, y: i32) -> u8 {
    let mut oc = 0;
    if y < 0 {
        oc |= 8;
    } else if y >= FH {
        oc |= 4;
    }
    if x < 0 {
        oc |= 1;
    } else if x >= FW {
        oc |= 2;
    }
    oc
}

fn draw_mline(r: &mut Rend, a: &AmState, ml: L, color: u8) {
    let ((ax, ay), (bx, by)) = ml;
    let mut o1 = 0u8;
    let mut o2 = 0u8;
    if ay > a.m_y2 {
        o1 = 8;
    } else if ay < a.m_y {
        o1 = 4;
    }
    if by > a.m_y2 {
        o2 = 8;
    } else if by < a.m_y {
        o2 = 4;
    }
    if o1 & o2 != 0 {
        return;
    }
    if ax < a.m_x {
        o1 |= 1;
    } else if ax > a.m_x2 {
        o1 |= 2;
    }
    if bx < a.m_x {
        o2 |= 1;
    } else if bx > a.m_x2 {
        o2 |= 2;
    }
    if o1 & o2 != 0 {
        return;
    }
    let mut p1 = (a.cx(ax), a.cy(ay));
    let mut p2 = (a.cx(bx), a.cy(by));
    o1 = outcode(p1.0, p1.1);
    o2 = outcode(p2.0, p2.1);
    if o1 & o2 != 0 {
        return;
    }
    while o1 | o2 != 0 {
        let outside = if o1 != 0 { o1 } else { o2 };
        let tmp = if outside & 8 != 0 {
            let dy = p1.1 - p2.1;
            let dx = p2.0 - p1.0;
            (p1.0 + (dx * p1.1) / dy, 0)
        } else if outside & 4 != 0 {
            let dy = p1.1 - p2.1;
            let dx = p2.0 - p1.0;
            (p1.0 + (dx * (p1.1 - FH)) / dy, FH - 1)
        } else if outside & 2 != 0 {
            let dy = p2.1 - p1.1;
            let dx = p2.0 - p1.0;
            (FW - 1, p1.1 + (dy * (FW - 1 - p1.0)) / dx)
        } else {
            let dy = p2.1 - p1.1;
            let dx = p2.0 - p1.0;
            (0, p1.1 + (dy * (-p1.0)) / dx)
        };
        if outside == o1 {
            p1 = tmp;
            o1 = outcode(p1.0, p1.1);
        } else {
            p2 = tmp;
            o2 = outcode(p2.0, p2.1);
        }
        if o1 & o2 != 0 {
            return;
        }
    }
    // Bresenham
    let dx = p2.0 - p1.0;
    let ax2 = 2 * dx.abs();
    let sx = if dx < 0 { -1 } else { 1 };
    let dy = p2.1 - p1.1;
    let ay2 = 2 * dy.abs();
    let sy = if dy < 0 { -1 } else { 1 };
    let (mut x, mut y) = p1;
    let mut put = |x: i32, y: i32| {
        if (0..FW).contains(&x) && (0..FH).contains(&y) {
            r.fb[(y * FW + x) as usize] = color;
        }
    };
    if ax2 > ay2 {
        let mut d = ay2 - ax2 / 2;
        loop {
            put(x, y);
            if x == p2.0 {
                return;
            }
            if d >= 0 {
                y += sy;
                d -= ax2;
            }
            x += sx;
            d += ay2;
        }
    } else {
        let mut d = ax2 - ay2 / 2;
        loop {
            put(x, y);
            if y == p2.1 {
                return;
            }
            if d >= 0 {
                x += sx;
                d -= ay2;
            }
            y += sy;
            d += ax2;
        }
    }
}

fn draw_char(r: &mut Rend, a: &AmState, shape: &[L], angle: Angle, color: u8, x: Fixed, y: Fixed) {
    for &((ax, ay), (bx, by)) in shape {
        let rot = |px: i32, py: i32| -> (i32, i32) {
            if angle == 0 {
                return (px, py);
            }
            let c = cos_a(angle);
            let s = sin_a(angle);
            (fmul(px, c).wrapping_sub(fmul(py, s)), fmul(px, s).wrapping_add(fmul(py, c)))
        };
        let (ax, ay) = rot(ax, ay);
        let (bx, by) = rot(bx, by);
        draw_mline(r, a, ((ax.wrapping_add(x), ay.wrapping_add(y)), (bx.wrapping_add(x), by.wrapping_add(y))), color);
    }
}

pub fn drawer(r: &mut Rend, g: &mut G) {
    for p in r.fb[..(FW * FH) as usize].iter_mut() {
        *p = 0;
    }
    let a = &g.ui.am;
    if a.grid {
        let unit = 128 << 16;
        let mut start = a.m_x;
        let m = start.wrapping_sub(g.bmaporgx) % unit;
        if m != 0 {
            start += unit - m;
        }
        let mut x = start;
        while x < a.m_x + a.m_w {
            draw_mline(r, a, ((x, a.m_y), (x, a.m_y + a.m_h)), 104);
            x += unit;
        }
        let mut start = a.m_y;
        let m = start.wrapping_sub(g.bmaporgy) % unit;
        if m != 0 {
            start += unit - m;
        }
        let mut y = start;
        while y < a.m_y + a.m_h {
            draw_mline(r, a, ((a.m_x, y), (a.m_x + a.m_w, y)), 104);
            y += unit;
        }
    }
    let pl = shown_player(g);
    let allmap = g.players[pl].powers[PW_ALLMAP] != 0;
    for l in &g.lines {
        let ml = ((l.v1.x, l.v1.y), (l.v2.x, l.v2.y));
        if a.cheating != 0 || l.flags & ML_MAPPED != 0 {
            if l.flags & ML_DONTDRAW != 0 && a.cheating == 0 {
                continue;
            }
            let color = if l.backsector == NONE {
                176
            } else if l.special == 39 {
                184
            } else if l.flags & ML_SECRET != 0 {
                176
            } else if g.sectors[l.backsector as usize].floorheight != g.sectors[l.frontsector as usize].floorheight {
                64
            } else if g.sectors[l.backsector as usize].ceilingheight != g.sectors[l.frontsector as usize].ceilingheight {
                231
            } else if a.cheating != 0 {
                96
            } else {
                continue;
            };
            draw_mline(r, a, ml, color);
        } else if allmap && l.flags & ML_DONTDRAW == 0 {
            draw_mline(r, a, ml, 99);
        }
    }
    if !g.netgame {
        let mo = &g.mobjs[g.players[pl].mo as usize];
        let shape: &[L] = if a.cheating != 0 { &CHEAT_ARROW } else { &ARROW };
        draw_char(r, a, shape, mo.angle, 209, mo.x, mo.y);
    } else {
        let colors = [112u8, 96, 64, 176];
        for i in 0..MAXPLAYERS {
            if g.deathmatch != 0 && !g.singledemo && i != pl {
                continue;
            }
            if !g.playeringame[i] {
                continue;
            }
            let p = &g.players[i];
            let color = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { colors[i] };
            let mo = &g.mobjs[p.mo as usize];
            draw_char(r, a, &ARROW, mo.angle, color, mo.x, mo.y);
        }
    }
    if a.cheating == 2 {
        for s in &g.sectors {
            let mut t = s.thinglist;
            while t != NONE {
                let m = &g.mobjs[t as usize];
                draw_char(r, a, &THING, m.angle, 112, m.x, m.y);
                t = m.snext;
            }
        }
    }
    r.fb[(FW * (FH + 1) / 2) as usize] = 96;
    for (i, &(mx, my)) in a.marks.iter().enumerate() {
        if mx != -1 {
            let fx = a.cx(mx);
            let fy = a.cy(my);
            if fx >= 0 && fx <= FW - 5 && fy >= 0 && fy <= FH - 6 {
                let l = crate::draw::lump(g, &format!("AMMNUM{}", i));
                crate::draw::draw_patch_buf(&mut r.fb, g, fx, fy, l, false);
            }
        }
    }
}
