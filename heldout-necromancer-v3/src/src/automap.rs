//! Automap (spec 10 §10.3).
use crate::game::*;
use crate::math::*;
use crate::stbar::Cheat;

const FW: i32 = 320;
const FH: i32 = 168;
const ZOOMIN: i32 = 66846;
const ZOOMOUT: i32 = 64250;
const R: i32 = (8 * (16 << 16)) / 7;
type ML = ((i32, i32), (i32, i32));
const PLAYER_ARROW: [ML; 7] = [
    ((-R + R / 8, 0), (R, 0)), ((R, 0), (R - R / 2, R / 4)), ((R, 0), (R - R / 2, -R / 4)),
    ((-R + R / 8, 0), (-R - R / 8, R / 4)), ((-R + R / 8, 0), (-R - R / 8, -R / 4)),
    ((-R + 3 * R / 8, 0), (-R + R / 8, R / 4)), ((-R + 3 * R / 8, 0), (-R + R / 8, -R / 4)),
];
const CHEAT_ARROW: [ML; 16] = [
    ((-R + R / 8, 0), (R, 0)), ((R, 0), (R - R / 2, R / 6)), ((R, 0), (R - R / 2, -R / 6)),
    ((-R + R / 8, 0), (-R - R / 8, R / 6)), ((-R + R / 8, 0), (-R - R / 8, -R / 6)),
    ((-R + 3 * R / 8, 0), (-R + R / 8, R / 6)), ((-R + 3 * R / 8, 0), (-R + R / 8, -R / 6)),
    ((-R / 2, 0), (-R / 2, -R / 6)), ((-R / 2, -R / 6), (-R / 2 + R / 6, -R / 6)), ((-R / 2 + R / 6, -R / 6), (-R / 2 + R / 6, R / 4)),
    ((-R / 6, 0), (-R / 6, -R / 6)), ((-R / 6, -R / 6), (0, -R / 6)), ((0, -R / 6), (0, R / 4)),
    ((R / 6, R / 4), (R / 6, -R / 7)), ((R / 6, -R / 7), (R / 6 + R / 32, -R / 7 - R / 32)), ((R / 6 + R / 32, -R / 7 - R / 32), (R / 6 + R / 10, -R / 7)),
];
const TRIANGLE: [ML; 3] = [((-32768, -45875), (65536, 0)), ((65536, 0), (-32768, 45875)), ((-32768, 45875), (-32768, -45875))];

pub struct AutoMap {
    stopped: bool, last: (i32, i32), m_x: i32, m_y: i32, m_w: i32, m_h: i32, m_x2: i32, m_y2: i32, old: (i32, i32, i32, i32),
    mtof: i32, ftom: i32, min_mtof: i32, max_mtof: i32, min_x: i32, min_y: i32, max_x: i32, max_y: i32,
    pan: (i32, i32), mtof_mul: i32, ftom_mul: i32, oldloc: (i32, i32),
    follow: bool, grid: bool, cheating: i32, big: bool, marks: [Option<(i32, i32)>; 10], marknum: usize, iddt: Cheat,
}
impl AutoMap {
    pub fn new() -> AutoMap {
        AutoMap {
            stopped: true, last: (-1, -1), m_x: 0, m_y: 0, m_w: 0, m_h: 0, m_x2: 0, m_y2: 0, old: (0, 0, 0, 0), mtof: 13107, ftom: 0,
            min_mtof: 0, max_mtof: 0, min_x: 0, min_y: 0, max_x: 0, max_y: 0, pan: (0, 0), mtof_mul: FRACUNIT, ftom_mul: FRACUNIT,
            oldloc: (0, 0), follow: true, grid: false, cheating: 0, big: false, marks: [None; 10], marknum: 0, iddt: Cheat::new("iddt", 0),
        }
    }
    fn to_map(&self, x: i32) -> i32 { fmul(x << 16, self.ftom) }
    fn to_frame(&self, x: i32) -> i32 { fmul(x, self.mtof) >> 16 }
    fn cx(&self, x: i32) -> i32 { self.to_frame(x - self.m_x) }
    fn cy(&self, y: i32) -> i32 { FH - self.to_frame(y - self.m_y) }
    fn corners(&mut self) { self.m_x2 = self.m_x + self.m_w; self.m_y2 = self.m_y + self.m_h; }
    fn activate_scale(&mut self) {
        self.m_x += self.m_w / 2;
        self.m_y += self.m_h / 2;
        self.m_w = self.to_map(FW);
        self.m_h = self.to_map(FH);
        self.m_x -= self.m_w / 2;
        self.m_y -= self.m_h / 2;
        self.corners();
    }
    fn set_scale(&mut self, s: i32) { self.mtof = s; self.ftom = fdiv(FRACUNIT, s); }
    fn change_loc(&mut self) {
        if self.pan != (0, 0) { self.follow = false; self.oldloc.0 = MAXINT; }
        self.m_x += self.pan.0;
        self.m_y += self.pan.1;
        let (hw, hh) = (self.m_w / 2, self.m_h / 2);
        if self.m_x + hw > self.max_x { self.m_x = self.max_x - hw } else if self.m_x + hw < self.min_x { self.m_x = self.min_x - hw }
        if self.m_y + hh > self.max_y { self.m_y = self.max_y - hh } else if self.m_y + hh < self.min_y { self.m_y = self.min_y - hh }
        self.corners();
    }
    fn clip(&self, a: (i32, i32), b: (i32, i32)) -> Option<((i32, i32), (i32, i32))> {
        let v = |p: (i32, i32)| if p.1 > self.m_y2 { 8 } else if p.1 < self.m_y { 4 } else { 0 };
        let h = |p: (i32, i32)| if p.0 < self.m_x { 1 } else if p.0 > self.m_x2 { 2 } else { 0 };
        let (mut o1, mut o2) = (v(a), v(b));
        if o1 & o2 != 0 { return None; }
        o1 |= h(a);
        o2 |= h(b);
        if o1 & o2 != 0 { return None; }
        let mut fa = (self.cx(a.0), self.cy(a.1));
        let mut fb = (self.cx(b.0), self.cy(b.1));
        let code = |p: (i32, i32)| (if p.1 < 0 { 8 } else if p.1 >= FH { 4 } else { 0 }) | (if p.0 < 0 { 1 } else if p.0 >= FW { 2 } else { 0 });
        o1 = code(fa);
        o2 = code(fb);
        if o1 & o2 != 0 { return None; }
        while o1 | o2 != 0 {
            let out = if o1 != 0 { o1 } else { o2 };
            let (dx, dy) = (fb.0 - fa.0, fa.1 - fb.1);
            let t = if out & 8 != 0 {
                (fa.0 + dx * fa.1 / dy, 0)
            } else if out & 4 != 0 {
                (fa.0 + dx * (fa.1 - FH) / dy, FH - 1)
            } else if out & 2 != 0 {
                (FW - 1, fa.1 - dy * (FW - 1 - fa.0) / dx)
            } else {
                (0, fa.1 - dy * -fa.0 / dx)
            };
            if out == o1 { fa = t; o1 = code(fa); } else { fb = t; o2 = code(fb); }
            if o1 & o2 != 0 { return None; }
        }
        Some((fa, fb))
    }
    fn mline(&self, scr: &mut [u8], a: (i32, i32), b: (i32, i32), color: u8) {
        let Some((a, b)) = self.clip(a, b) else { return };
        let ok = |p: (i32, i32)| (0..FW).contains(&p.0) && (0..FH).contains(&p.1);
        if !ok(a) || !ok(b) { return; }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let (ax, ay) = (2 * dx.abs(), 2 * dy.abs());
        let (sx, sy) = (if dx < 0 { -1 } else { 1 }, if dy < 0 { -1 } else { 1 });
        let (mut x, mut y) = a;
        let mut d = if ax > ay { ay - ax / 2 } else { ax - ay / 2 };
        loop {
            scr[(y * FW + x) as usize] = color;
            if ax > ay {
                if x == b.0 { return; }
                if d >= 0 { y += sy; d -= ax; }
                x += sx;
                d += ay;
            } else {
                if y == b.1 { return; }
                if d >= 0 { x += sx; d -= ay; }
                y += sy;
                d += ax;
            }
        }
    }
    fn shape(&self, scr: &mut [u8], lines: &[ML], scale: i32, angle: u32, color: u8, x: i32, y: i32) {
        let tr = |p: (i32, i32)| {
            let (mut px, mut py) = p;
            if scale != 0 { px = fmul(scale, px); py = fmul(scale, py); }
            if angle != 0 {
                let t = fmul(px, fcos(angle)) - fmul(py, fsin(angle));
                py = fmul(px, fsin(angle)) + fmul(py, fcos(angle));
                px = t;
            }
            (px + x, py + y)
        };
        for &(a, b) in lines { self.mline(scr, tr(a), tr(b), color); }
    }
}

impl Game {
    fn am_player(&self) -> usize { if self.playeringame[self.consoleplayer] { self.consoleplayer } else { self.playeringame.iter().position(|&b| b).unwrap_or(0) } }
    fn am_mo(&self) -> (i32, i32) { let m = &self.mobjs[self.players[self.am_player()].mo]; (m.x, m.y) }
    pub fn am_stop(&mut self) {
        self.automapactive = false;
        self.am.stopped = true;
        self.st_responder(1); // malformed "exited" event reaches the cheat matchers
    }
    fn am_start(&mut self) {
        if !self.am.stopped { self.am_stop(); }
        self.am.stopped = false;
        if self.am.last != (self.gamemap, self.gameepisode) {
            let a = &mut self.am;
            a.marks = [None; 10];
            a.marknum = 0;
            let (mut x0, mut y0, mut x1, mut y1) = (MAXINT, MAXINT, -MAXINT, -MAXINT);
            for v in &self.vertexes {
                if v.x < x0 { x0 = v.x } else if v.x > x1 { x1 = v.x }
                if v.y < y0 { y0 = v.y } else if v.y > y1 { y1 = v.y }
            }
            (a.min_x, a.min_y, a.max_x, a.max_y) = (x0, y0, x1, y1);
            a.min_mtof = fdiv(FW << 16, x1 - x0).min(fdiv(FH << 16, y1 - y0));
            a.max_mtof = fdiv(FH << 16, 2 * 16 * FRACUNIT);
            let mut s = fdiv(a.min_mtof, 45875);
            if s > a.max_mtof { s = a.min_mtof; }
            a.set_scale(s);
            a.last = (self.gamemap, self.gameepisode);
        }
        self.automapactive = true;
        let (px, py) = self.am_mo();
        let a = &mut self.am;
        a.oldloc.0 = MAXINT;
        a.pan = (0, 0);
        a.mtof_mul = FRACUNIT;
        a.ftom_mul = FRACUNIT;
        a.m_w = a.to_map(FW);
        a.m_h = a.to_map(FH);
        a.m_x = px - a.m_w / 2;
        a.m_y = py - a.m_h / 2;
        a.change_loc();
        a.old = (a.m_x, a.m_y, a.m_w, a.m_h);
        self.st.firsttime = true;
    }
    pub fn am_responder(&mut self, down: bool, key: i32) -> bool {
        use crate::menu::*;
        if !self.automapactive {
            if down && key == KEY_TAB { self.am_start(); self.viewactive = false; return true; }
            return false;
        }
        let step = self.am.to_map(4);
        if !down {
            if !self.am.follow {
                match key { KEY_RIGHT | KEY_LEFT => self.am.pan.0 = 0, KEY_UP | KEY_DOWN => self.am.pan.1 = 0, _ => {} }
            }
            if key == '-' as i32 || key == '=' as i32 { self.am.mtof_mul = FRACUNIT; self.am.ftom_mul = FRACUNIT; }
            return false;
        }
        let mut rc = true;
        let mut msg = None;
        let pl = self.am_player();
        let (px, py) = self.am_mo();
        let a = &mut self.am;
        match key {
            KEY_RIGHT | KEY_LEFT | KEY_UP | KEY_DOWN if a.follow => rc = false,
            KEY_RIGHT => a.pan.0 = step,
            KEY_LEFT => a.pan.0 = -step,
            KEY_UP => a.pan.1 = step,
            KEY_DOWN => a.pan.1 = -step,
            45 => { a.mtof_mul = ZOOMOUT; a.ftom_mul = ZOOMIN }
            61 => { a.mtof_mul = ZOOMIN; a.ftom_mul = ZOOMOUT }
            KEY_TAB => { a.big = false; self.viewactive = true; self.am_stop() }
            48 => {
                a.big = !a.big;
                if a.big {
                    a.old = (a.m_x, a.m_y, a.m_w, a.m_h);
                    a.set_scale(a.min_mtof);
                    a.activate_scale();
                } else {
                    a.m_w = a.old.2;
                    a.m_h = a.old.3;
                    if a.follow { a.m_x = px - a.m_w / 2; a.m_y = py - a.m_h / 2; } else { a.m_x = a.old.0; a.m_y = a.old.1; }
                    a.corners();
                    a.set_scale(fdiv(FW << 16, a.m_w));
                }
            }
            102 => { a.follow = !a.follow; a.oldloc.0 = MAXINT; msg = Some(if a.follow { "AMSTR_FOLLOWON" } else { "AMSTR_FOLLOWOFF" }) }
            103 => { a.grid = !a.grid; msg = Some(if a.grid { "AMSTR_GRIDON" } else { "AMSTR_GRIDOFF" }) }
            109 => {
                let n = a.marknum;
                a.marks[n] = Some((a.m_x + a.m_w / 2, a.m_y + a.m_h / 2));
                a.marknum = (n + 1) % 10;
                self.players[pl].message = Some(format!("{} {}", self.s("AMSTR_MARKEDSPOT"), n));
            }
            99 => { a.marks = [None; 10]; a.marknum = 0; msg = Some("AMSTR_MARKSCLEARED") }
            _ => rc = false,
        }
        if let Some(m) = msg { self.players[pl].message = Some(self.s(m)); }
        if self.deathmatch == 0 && self.am.iddt.check(key as u8) { rc = false; self.am.cheating = (self.am.cheating + 1) % 3; }
        rc
    }
    pub fn am_ticker(&mut self) {
        if !self.automapactive { return; }
        let mo = self.am_mo();
        let a = &mut self.am;
        if a.follow && a.oldloc != mo {
            a.m_x = a.to_map(a.to_frame(mo.0)) - a.m_w / 2;
            a.m_y = a.to_map(a.to_frame(mo.1)) - a.m_h / 2;
            a.corners();
            a.oldloc = mo;
        }
        if a.ftom_mul != FRACUNIT {
            let s = fmul(a.mtof, a.mtof_mul);
            a.set_scale(s.min(a.max_mtof).max(a.min_mtof));
            a.activate_scale();
        }
        if a.pan != (0, 0) { a.change_loc(); }
    }
    pub fn am_drawer(&mut self) {
        let mut scr = std::mem::take(&mut self.gfx.screens[0]);
        scr[..(FW * FH) as usize].fill(0);
        let a = &self.am;
        if a.grid {
            let b = 128 << 16;
            let first = |m: i32, org: i32| if (m - org) % b != 0 { m + b - (m - org) % b } else { m };
            let mut x = first(a.m_x, self.bmaporgx);
            while x < a.m_x2 { a.mline(&mut scr, (x, a.m_y), (x, a.m_y2), 104); x += b; }
            let mut y = first(a.m_y, self.bmaporgy);
            while y < a.m_y2 { a.mline(&mut scr, (a.m_x, y), (a.m_x2, y), 104); y += b; }
        }
        let pl = &self.players[self.am_player()];
        for l in &self.lines {
            let color = if a.cheating != 0 || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && a.cheating == 0 { continue; }
                if l.back == NIL { 176 } else {
                    let (f, b) = (&self.sectors[l.front], &self.sectors[l.back]);
                    if l.special == 39 { 184 }
                    else if l.flags & ML_SECRET != 0 { 176 }
                    else if f.floorheight != b.floorheight { 64 }
                    else if f.ceilingheight != b.ceilingheight { 231 }
                    else if a.cheating != 0 { 96 }
                    else { continue }
                }
            } else if pl.powers[PW_ALLMAP] != 0 && l.flags & ML_DONTDRAW == 0 { 99 } else { continue };
            a.mline(&mut scr, (l.v1.x, l.v1.y), (l.v2.x, l.v2.y), color);
        }
        if !self.netgame {
            let m = &self.mobjs[pl.mo];
            a.shape(&mut scr, if a.cheating != 0 { &CHEAT_ARROW } else { &PLAYER_ARROW }, 0, m.angle, 209, m.x, m.y);
        } else {
            for i in 0..4 {
                if !self.playeringame[i] || (self.deathmatch != 0 && !self.singledemo && i != self.am_player()) { continue; }
                let p = &self.players[i];
                let m = &self.mobjs[p.mo];
                a.shape(&mut scr, &PLAYER_ARROW, 0, m.angle, if p.powers[PW_INVISIBILITY] != 0 { 246 } else { [112, 96, 64, 176][i] }, m.x, m.y);
            }
        }
        if a.cheating == 2 {
            for s in &self.sectors {
                let mut t = s.thinglist;
                while t != NIL {
                    let m = &self.mobjs[t];
                    a.shape(&mut scr, &TRIANGLE, 16 << 16, m.angle, 112, m.x, m.y);
                    t = m.snext;
                }
            }
        }
        scr[((FW * (FH + 1)) / 2) as usize] = 96;
        let marks: Vec<(usize, i32, i32)> = a.marks.iter().enumerate().filter_map(|(i, m)| m.map(|m| (i, a.cx(m.0), a.cy(m.1)))).collect();
        self.gfx.screens[0] = scr;
        for (i, x, y) in marks { if x >= 0 && x <= FW - 5 && y >= 0 && y <= FH - 6 { self.patch(x, y, 0, &format!("AMMNUM{}", i)); } }
    }
}
