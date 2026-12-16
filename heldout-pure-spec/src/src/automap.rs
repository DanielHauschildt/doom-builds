//! The automap (spec chapter 10 section 3).
use crate::fixed::*;
use crate::game::*;
use crate::input::*;

const W: i32 = 320;
const H: i32 = 168;
const MAXSCALE: i32 = 344064;

pub struct Automap {
    pub active: bool,
    /// a new or loaded game closed the map: the cheats get their key later
    pub pending_exit: bool,
    last: (i32, i32),
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    min: (i32, i32),
    max: (i32, i32),
    minscale: i32,
    scale: i32,
    inv: i32,
    oldloc: (i32, i32),
    pan: (i32, i32),
    zoom: i32,
    marks: [Option<(i32, i32)>; 10],
    marknum: usize,
    follow: bool,
    grid: bool,
    cheat: i32,
    big: bool,
    saved: (i32, i32, i32, i32),
}

impl Default for Automap {
    fn default() -> Automap {
        Automap {
            active: false, pending_exit: false, last: (-1, -1), x: 0, y: 0, w: 0, h: 0, min: (0, 0), max: (0, 0), minscale: 1,
            scale: FRACUNIT, inv: FRACUNIT, oldloc: (i32::MAX, 0), pan: (0, 0), zoom: FRACUNIT, marks: [None; 10], marknum: 0,
            follow: true, grid: false, cheat: 0, big: false, saved: (0, 0, 0, 0),
        }
    }
}

impl Automap {
    fn mtof(&self, v: i32) -> i32 {
        fmul(v, self.scale) >> 16
    }
    fn ftom(&self, v: i32) -> i32 {
        fmul(v << 16, self.inv)
    }
    fn set_scale(&mut self, s: i32) {
        self.scale = s;
        self.inv = fdiv(FRACUNIT, s);
    }
    fn rescale(&mut self) {
        self.x = self.x.wrapping_add(self.w / 2);
        self.y = self.y.wrapping_add(self.h / 2);
        self.w = self.ftom(W);
        self.h = self.ftom(H);
        self.x = self.x.wrapping_sub(self.w / 2);
        self.y = self.y.wrapping_sub(self.h / 2);
    }
    fn move_window(&mut self) {
        if self.pan != (0, 0) {
            self.follow = false;
            self.oldloc.0 = i32::MAX;
        }
        self.x = self.x.wrapping_add(self.pan.0);
        self.y = self.y.wrapping_add(self.pan.1);
        let (hw, hh) = (self.w / 2, self.h / 2);
        self.x = self.x.wrapping_add(hw).min(self.max.0).max(self.min.0) - hw;
        self.y = self.y.wrapping_add(hh).min(self.max.1).max(self.min.1) - hh;
    }
    fn col(&self, x: i32) -> i32 {
        self.mtof(x.wrapping_sub(self.x))
    }
    fn row(&self, y: i32) -> i32 {
        H - self.mtof(y.wrapping_sub(self.y))
    }
}

const ARROW: [[i32; 4]; 7] = [
    [-1048576, 0, 1198372, 0],
    [1198372, 0, 599186, 299593],
    [1198372, 0, 599186, -299593],
    [-1048576, 0, -1348168, 299593],
    [-1048576, 0, -1348168, -299593],
    [-748983, 0, -1048576, 299593],
    [-748983, 0, -1048576, -299593],
];
const CHEATARROW: [[i32; 4]; 16] = [
    [-1048576, 0, 1198372, 0],
    [1198372, 0, 599186, 199728],
    [1198372, 0, 599186, -199728],
    [-1048576, 0, -1348168, 199728],
    [-1048576, 0, -1348168, -199728],
    [-748983, 0, -1048576, 199728],
    [-748983, 0, -1048576, -199728],
    [-599186, 0, -599186, -199728],
    [-599186, -199728, -399458, -199728],
    [-399458, -199728, -399458, 299593],
    [-199728, 0, -199728, -199728],
    [-199728, -199728, 0, -199728],
    [0, -199728, 0, 299593],
    [199728, 299593, 199728, -171196],
    [199728, -171196, 237177, -208645],
    [237177, -208645, 319565, -171196],
];
const TRIANGLE: [[i32; 4]; 3] = [
    [-524288, -734000, 1048576, 0],
    [1048576, 0, -524288, 734000],
    [-524288, 734000, -524288, -734000],
];

impl Game {
    fn am_player(&self) -> usize {
        if self.ingame[self.consoleplayer] {
            self.consoleplayer
        } else {
            (0..4).find(|&i| self.ingame[i]).unwrap_or(0)
        }
    }
    fn am_body(&self) -> (i32, i32) {
        self.players[self.am_player()].mo.map_or((0, 0), |m| (self.m(m).x, self.m(m).y))
    }

    pub fn am_stop(&mut self) {
        self.am.active = false;
        self.cheat_key(0);
    }
    fn am_start(&mut self) {
        if self.am.pending_exit {
            self.am.pending_exit = false;
            self.cheat_key(0);
        }
        if self.am.last != (self.map, self.episode) {
            self.am.last = (self.map, self.episode);
            let a = &mut self.am;
            a.marks = [None; 10];
            a.marknum = 0;
            a.min = (i32::MAX, i32::MAX);
            a.max = (-i32::MAX, -i32::MAX);
            for v in &self.vertices {
                if v.x < a.min.0 { a.min.0 = v.x } else if v.x > a.max.0 { a.max.0 = v.x }
                if v.y < a.min.1 { a.min.1 = v.y } else if v.y > a.max.1 { a.max.1 = v.y }
            }
            let sx = fdiv(W << 16, a.max.0.wrapping_sub(a.min.0));
            let sy = fdiv(H << 16, a.max.1.wrapping_sub(a.min.1));
            a.minscale = sx.min(sy);
            let s = fdiv(a.minscale, 45875);
            a.set_scale(if s > MAXSCALE { a.minscale } else { s });
        }
        let (px, py) = self.am_body();
        let a = &mut self.am;
        a.active = true;
        a.oldloc.0 = i32::MAX;
        a.pan = (0, 0);
        a.zoom = FRACUNIT;
        a.w = a.ftom(W);
        a.h = a.ftom(H);
        a.x = px.wrapping_sub(a.w / 2);
        a.y = py.wrapping_sub(a.h / 2);
        a.move_window();
        a.saved = (a.x, a.y, a.w, a.h);
        self.st_redraw();
    }

    /// Returns true if the key was used.
    pub fn am_responder(&mut self, k: u8, down: bool) -> bool {
        if !self.am.active {
            if down && k == KEY_TAB {
                self.am_start();
                self.viewactive = false;
                return true;
            }
            return false;
        }
        let a = &mut self.am;
        if !down {
            match k {
                KEY_RIGHT | KEY_LEFT if !a.follow => a.pan.0 = 0,
                KEY_UP | KEY_DOWN if !a.follow => a.pan.1 = 0,
                b'=' | b'-' => a.zoom = FRACUNIT,
                _ => {}
            }
            return false;
        }
        let p = self.consoleplayer;
        let mut used = true;
        match k {
            KEY_RIGHT if !a.follow => a.pan.0 = a.ftom(4),
            KEY_LEFT if !a.follow => a.pan.0 = -a.ftom(4),
            KEY_UP if !a.follow => a.pan.1 = a.ftom(4),
            KEY_DOWN if !a.follow => a.pan.1 = -a.ftom(4),
            b'=' => a.zoom = 66846,
            b'-' => a.zoom = 64250,
            KEY_TAB => {
                a.big = false;
                self.viewactive = true;
                self.am_stop();
            }
            b'0' => {
                a.big = !a.big;
                if a.big {
                    a.saved = (a.x, a.y, a.w, a.h);
                    let s = a.minscale;
                    a.set_scale(s);
                    a.rescale();
                } else {
                    let (px, py) = self.am_body();
                    let a = &mut self.am;
                    a.w = a.saved.2;
                    a.h = a.saved.3;
                    if a.follow {
                        a.x = px.wrapping_sub(a.w / 2);
                        a.y = py.wrapping_sub(a.h / 2);
                    } else {
                        a.x = a.saved.0;
                        a.y = a.saved.1;
                    }
                    let s = fdiv(W << 16, a.w);
                    a.set_scale(s);
                }
            }
            b'f' => {
                a.follow = !a.follow;
                a.oldloc.0 = i32::MAX;
                let on = a.follow;
                self.msg(p, if on { "follow mode on" } else { "follow mode off" });
            }
            b'g' => {
                a.grid = !a.grid;
                let on = a.grid;
                self.msg(p, if on { "grid on" } else { "grid off" });
            }
            b'm' => {
                let n = a.marknum;
                a.marks[n] = Some((a.x.wrapping_add(a.w / 2), a.y.wrapping_add(a.h / 2)));
                a.marknum = (n + 1) % 10;
                let t = format!("{} {}", self.txt("marked spot"), n);
                self.players[p].message = Some(t);
            }
            b'c' => {
                a.marks = [None; 10];
                a.marknum = 0;
                self.msg(p, "marks cleared");
            }
            _ => used = false,
        }
        if (self.deathmatch == 0 || self.version <= V18) && self.cheats.amap_key(k) {
            used = false;
            self.am.cheat = (self.am.cheat + 1) % 3;
        }
        used
    }

    pub fn am_ticker(&mut self) {
        if !self.am.active {
            return;
        }
        let b = self.am_body();
        let a = &mut self.am;
        if a.follow && a.oldloc != b {
            a.x = a.ftom(a.mtof(b.0)).wrapping_sub(a.w / 2);
            a.y = a.ftom(a.mtof(b.1)).wrapping_sub(a.h / 2);
            a.oldloc = b;
        }
        if a.zoom != FRACUNIT {
            let s = fmul(a.scale, a.zoom);
            a.set_scale(if s < a.minscale { a.minscale } else { s.min(MAXSCALE) });
            a.rescale();
        }
        if a.pan != (0, 0) {
            a.move_window();
        }
    }

    // ---- drawing ----
    pub fn am_drawer(&mut self) {
        self.screen[..(W * H) as usize].fill(0);
        let a = &self.am;
        let (x0, y0, x1, y1) = (a.x, a.y, a.x.wrapping_add(a.w), a.y.wrapping_add(a.h));
        let mut out = std::mem::take(&mut self.screen);
        let a = &self.am;
        let cell = 128 * FRACUNIT;
        if a.grid {
            let first = |s: i32, o: i32| {
                let r = s.wrapping_sub(o) % cell;
                if r != 0 { s.wrapping_add(cell - r) } else { s }
            };
            let mut x = first(x0, self.borgx);
            while x < x1 {
                a.line(&mut out, x, y0, x, y1, 104);
                x = x.wrapping_add(cell);
            }
            let mut y = first(y0, self.borgy);
            while y < y1 {
                a.line(&mut out, x0, y, x1, y, 104);
                y = y.wrapping_add(cell);
            }
        }
        let pl = &self.players[self.am_player()];
        for l in &self.lines {
            let color = if a.cheat != 0 || l.flags & 256 != 0 {
                if l.flags & 128 != 0 && a.cheat == 0 {
                    continue;
                }
                match l.back {
                    None => 176,
                    Some(b) => {
                        let (f, b) = (&self.sectors[l.front], &self.sectors[b]);
                        if l.special == 39 {
                            184
                        } else if l.flags & 32 != 0 {
                            176
                        } else if f.floor != b.floor {
                            64
                        } else if f.ceil != b.ceil {
                            231
                        } else if a.cheat != 0 {
                            96
                        } else {
                            continue;
                        }
                    }
                }
            } else if pl.powers[PW_ALLMAP] != 0 && l.flags & 128 == 0 {
                99
            } else {
                continue;
            };
            a.line(&mut out, l.v1.x, l.v1.y, l.v2.x, l.v2.y, color);
        }
        if !self.netgame {
            if let Some(m) = pl.mo {
                let m = self.m(m);
                if a.cheat != 0 {
                    a.shape(&mut out, &CHEATARROW, m, 209);
                } else {
                    a.shape(&mut out, &ARROW, m, 209);
                }
            }
        } else {
            for i in 0..4 {
                let p = &self.players[i];
                if (self.deathmatch != 0 && !self.singledemo && i != self.am_player()) || !self.ingame[i] {
                    continue;
                }
                let c = if p.powers[PW_INVIS] != 0 { 246 } else { [112, 96, 64, 176][i] };
                if let Some(m) = p.mo {
                    a.shape(&mut out, &ARROW, self.m(m), c);
                }
            }
        }
        if a.cheat == 2 {
            for s in &self.sectors[..self.nsec] {
                let mut t = s.things;
                while let Some(m) = t {
                    let m = self.m(m);
                    a.shape(&mut out, &TRIANGLE, m, 112);
                    t = m.snext;
                }
            }
        }
        out[(84 * 320 + 160) as usize] = 96;
        let marks: Vec<(usize, i32, i32)> =
            a.marks.iter().enumerate().filter_map(|(i, m)| m.map(|m| (i, a.col(m.0), a.row(m.1)))).collect();
        self.screen = out;
        for (i, x, y) in marks {
            if (0..=315).contains(&x) && (0..=162).contains(&y) {
                self.draw_name(x, y, &format!("AMMNUM{}", i));
            }
        }
    }
}

impl Automap {
    fn shape(&self, out: &mut [u8], s: &[[i32; 4]], m: &Mobj, color: u8) {
        let turn = |x: i32, y: i32| {
            if m.angle == 0 {
                (x, y)
            } else {
                let (s, c) = (sin_a(m.angle), cos_a(m.angle));
                (fmul(x, c).wrapping_sub(fmul(y, s)), fmul(x, s).wrapping_add(fmul(y, c)))
            }
        };
        for l in s {
            let (a, b) = turn(l[0], l[1]);
            let (c, d) = turn(l[2], l[3]);
            self.line(out, a.wrapping_add(m.x), b.wrapping_add(m.y), c.wrapping_add(m.x), d.wrapping_add(m.y), color);
        }
    }

    fn line(&self, out: &mut [u8], ax: i32, ay: i32, bx: i32, by: i32, color: u8) {
        let (x2, y2) = (self.x.wrapping_add(self.w), self.y.wrapping_add(self.h));
        if (ay > y2 && by > y2) || (ay < self.y && by < self.y) || (ax < self.x && bx < self.x) || (ax > x2 && bx > x2) {
            return;
        }
        let mut p = [(self.col(ax), self.row(ay)), (self.col(bx), self.row(by))];
        let code = |(x, y): (i32, i32)| {
            (if y < 0 { 8 } else if y >= H { 4 } else { 0 }) | (if x < 0 { 1 } else if x >= W { 2 } else { 0 })
        };
        let mut o = [code(p[0]), code(p[1])];
        if o[0] & o[1] != 0 {
            return;
        }
        while o[0] | o[1] != 0 {
            let k = if o[0] != 0 { 0 } else { 1 };
            let ((fx, fy), (sx, sy)) = (p[0], p[1]);
            let q = if o[k] & 8 != 0 {
                (fx + (sx - fx).wrapping_mul(fy) / (fy - sy), 0)
            } else if o[k] & 4 != 0 {
                (fx + (sx - fx).wrapping_mul(fy - H) / (fy - sy), H - 1)
            } else if o[k] & 2 != 0 {
                (W - 1, fy + (sy - fy).wrapping_mul(W - 1 - fx) / (sx - fx))
            } else {
                (0, fy + (sy - fy).wrapping_mul(-fx) / (sx - fx))
            };
            p[k] = q;
            o[k] = code(q);
            if o[0] & o[1] != 0 {
                return;
            }
        }
        let ((mut x, mut y), (ex, ey)) = (p[0], p[1]);
        let (dx, dy) = (ex - x, ey - y);
        let (a, b) = (2 * dx.abs(), 2 * dy.abs());
        let (sx, sy) = (if dx < 0 { -1 } else { 1 }, if dy < 0 { -1 } else { 1 });
        let mut put = |x: i32, y: i32| out[(y * 320 + x) as usize] = color;
        if a > b {
            let mut d = b - a / 2;
            loop {
                put(x, y);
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
                put(x, y);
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
}
