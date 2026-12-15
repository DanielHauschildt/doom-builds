//! Automap (chapter 10 §3)
use crate::data::*;
use crate::game::*;
use crate::input::*;

const W: i32 = 320;
const H: i32 = 168;
pub struct Automap {
    pub active: bool,
    stopped: bool,
    level: (i32, i32),
    pub follow: bool,
    grid: bool,
    cheat: i32,
    cheatpos: usize,
    big: bool,
    scale: i32,
    inv: i32,
    minscale: i32,
    maxscale: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    old: (i32, i32, i32, i32),
    lim: [i32; 4],
    pan: (i32, i32),
    zoom: i32,
    oldloc: Option<(i32, i32)>,
    marks: [Option<(i32, i32)>; 10],
    marknum: usize,
    plr: usize,
}
impl Automap {
    pub fn new() -> Automap {
        Automap {
            active: false,
            stopped: true,
            level: (-1, -1),
            follow: true,
            grid: false,
            cheat: 0,
            cheatpos: 0,
            big: false,
            scale: 13107,
            inv: 327680,
            minscale: FU,
            maxscale: 344064,
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            old: (0, 0, 0, 0),
            lim: [0; 4],
            pan: (0, 0),
            zoom: FU,
            oldloc: None,
            marks: [None; 10],
            marknum: 0,
            plr: 0,
        }
    }
    fn ftom(&self, p: i32) -> i32 {
        fmul(p << 16, self.inv)
    }
    fn mtof(&self, d: i32) -> i32 {
        fmul(d, self.scale) >> 16
    }
    fn size(&mut self) {
        self.w = self.ftom(W);
        self.h = self.ftom(H);
    }
    fn set_scale(&mut self, s: i32) {
        self.scale = s;
        self.inv = fdiv(FU, s);
    }
    fn rescale(&mut self) {
        self.x = self.x.wrapping_add(self.w / 2);
        self.y = self.y.wrapping_add(self.h / 2);
        self.size();
        self.x = self.x.wrapping_sub(self.w / 2);
        self.y = self.y.wrapping_sub(self.h / 2);
    }
    /// panning, with the center limited to the level
    fn shift(&mut self) {
        if self.pan != (0, 0) {
            self.follow = false;
            self.oldloc = None;
        }
        self.x = self.x.wrapping_add(self.pan.0);
        self.y = self.y.wrapping_add(self.pan.1);
        let (hw, hh) = (self.w >> 1, self.h >> 1);
        let [x0, x1, y0, y1] = self.lim;
        if self.x.wrapping_add(hw) > x1 {
            self.x = x1.wrapping_sub(hw)
        } else if self.x.wrapping_add(hw) < x0 {
            self.x = x0.wrapping_sub(hw)
        }
        if self.y.wrapping_add(hh) > y1 {
            self.y = y1.wrapping_sub(hh)
        } else if self.y.wrapping_add(hh) < y0 {
            self.y = y0.wrapping_sub(hh)
        }
    }
    fn at(&self, x: i32, y: i32) -> (i32, i32) {
        (self.mtof(x.wrapping_sub(self.x)), H - self.mtof(y.wrapping_sub(self.y)))
    }
    fn line(&self, scr: &mut [u8], a: (i32, i32), b: (i32, i32), col: u8) {
        let (x2, y2) = (self.x.wrapping_add(self.w), self.y.wrapping_add(self.h));
        if (a.1 > y2 && b.1 > y2) || (a.1 < self.y && b.1 < self.y) || (a.0 < self.x && b.0 < self.x) || (a.0 > x2 && b.0 > x2) {
            return;
        }
        let code = |p: (i32, i32)| -> i32 {
            (if p.1 < 0 {
                8
            } else if p.1 >= H {
                4
            } else {
                0
            }) | (if p.0 < 0 {
                1
            } else if p.0 >= W {
                2
            } else {
                0
            })
        };
        let (mut f, mut g) = (self.at(a.0, a.1), self.at(b.0, b.1));
        let (mut c1, mut c2) = (code(f), code(g));
        if c1 & c2 != 0 {
            return;
        }
        while c1 | c2 != 0 {
            let o = if c1 != 0 { c1 } else { c2 };
            let (dx, dy) = (g.0.wrapping_sub(f.0) as i64, f.1.wrapping_sub(g.1) as i64);
            let p = if o & 8 != 0 {
                (f.0 + (dx * f.1 as i64 / dy) as i32, 0)
            } else if o & 4 != 0 {
                (f.0 + (dx * (f.1 - H) as i64 / dy) as i32, H - 1)
            } else if o & 2 != 0 {
                (W - 1, f.1 + (-dy * (W - 1 - f.0) as i64 / dx) as i32)
            } else {
                (0, f.1 + (-dy * -(f.0 as i64) / dx) as i32)
            };
            if c1 != 0 {
                f = p;
                c1 = code(f);
            } else {
                g = p;
                c2 = code(g);
            }
            if c1 & c2 != 0 {
                return;
            }
        }
        let (dx, dy) = (g.0 - f.0, g.1 - f.1);
        let (ax, ay) = (2 * dx.abs(), 2 * dy.abs());
        let (sx, sy) = (if dx < 0 { -1 } else { 1 }, if dy < 0 { -1 } else { 1 });
        let (mut x, mut y) = f;
        let mut d = if ax > ay { ay - ax / 2 } else { ax - ay / 2 };
        loop {
            scr[(y * 320 + x) as usize] = col;
            if ax > ay {
                if x == g.0 {
                    return;
                }
                if d >= 0 {
                    y += sy;
                    d -= ax;
                }
                x += sx;
                d += ay;
            } else {
                if y == g.1 {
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
    fn shape(&self, scr: &mut [u8], s: &[[i32; 4]], a: u32, col: u8, x: i32, y: i32) {
        let t = |px: i32, py: i32| {
            let (px, py) = if a != 0 {
                (fmul(px, cosa(a)).wrapping_sub(fmul(py, sina(a))), fmul(px, sina(a)).wrapping_add(fmul(py, cosa(a))))
            } else {
                (px, py)
            };
            (px.wrapping_add(x), py.wrapping_add(y))
        };
        for l in s {
            self.line(scr, t(l[0], l[1]), t(l[2], l[3]), col);
        }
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
const CHEAT_ARROW: [[i32; 4]; 16] = [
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
const THING: [[i32; 4]; 3] = [[-524288, -734000, 1048576, 0], [1048576, 0, -524288, 734000], [-524288, 734000, -524288, -734000]];

impl Game {
    pub fn am_start(&mut self) {
        if !self.am.stopped {
            self.am_stop();
        }
        self.am.stopped = false;
        let lv = (self.map, self.episode);
        if self.am.level != lv {
            self.am.level = lv;
            let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, -i32::MAX, -i32::MAX);
            for &(x, y) in &self.l.vertexes {
                if x < x0 {
                    x0 = x
                } else if x > x1 {
                    x1 = x
                }
                if y < y0 {
                    y0 = y
                } else if y > y1 {
                    y1 = y
                }
            }
            let a = &mut self.am;
            a.lim = [x0, x1, y0, y1];
            a.minscale = fdiv(W << 16, x1.wrapping_sub(x0)).min(fdiv(H << 16, y1.wrapping_sub(y0)));
            a.marks = [None; 10];
            a.marknum = 0;
            let mut s = fdiv(a.minscale, 45875);
            if s > a.maxscale {
                s = a.minscale;
            }
            a.set_scale(s);
        }
        self.am.active = true;
        let a = &mut self.am;
        a.oldloc = None;
        a.pan = (0, 0);
        a.zoom = FU;
        a.size();
        self.am.plr = if self.playeringame[self.consoleplayer] {
            self.consoleplayer
        } else {
            (0..4).find(|&i| self.playeringame[i]).unwrap_or(0)
        };
        let (px, py) = self.am_body();
        let a = &mut self.am;
        a.x = px.wrapping_sub(a.w / 2);
        a.y = py.wrapping_sub(a.h / 2);
        a.shift();
        a.old = (a.x, a.y, a.w, a.h);
        self.st.first = true;
    }
    fn am_body(&self) -> (i32, i32) {
        let m = self.players[self.am.plr].mo;
        if m >= 0 {
            (self.mobjs[m as usize].x, self.mobjs[m as usize].y)
        } else {
            (0, 0)
        }
    }
    pub fn am_stop(&mut self) {
        self.am.active = false;
        self.am.stopped = true;
        self.cheat_key(0);
    }
    /// true: the key is used up
    pub fn am_key(&mut self, key: u8, down: bool) -> bool {
        if !self.am.active {
            if down && key == K_TAB {
                self.viewactive = false;
                self.am_start();
                return true;
            }
            return false;
        }
        if !down {
            let a = &mut self.am;
            match key {
                K_LEFT | K_RIGHT if !a.follow => a.pan.0 = 0,
                K_UP | K_DOWN if !a.follow => a.pan.1 = 0,
                b'-' | b'=' => a.zoom = FU,
                _ => {}
            }
            return false;
        }
        let mut used = true;
        let mut msg = None;
        let (bx, by) = self.am_body();
        let a = &mut self.am;
        match key {
            K_RIGHT | K_LEFT | K_UP | K_DOWN => {
                if a.follow {
                    used = false;
                } else {
                    let d = a.ftom(4);
                    match key {
                        K_RIGHT => a.pan.0 = d,
                        K_LEFT => a.pan.0 = -d,
                        K_UP => a.pan.1 = d,
                        _ => a.pan.1 = -d,
                    }
                }
            }
            b'=' => a.zoom = 66846,
            b'-' => a.zoom = 64250,
            K_TAB => {
                a.big = false;
                self.viewactive = true;
                self.am_stop();
            }
            b'0' => {
                a.big = !a.big;
                if a.big {
                    a.old = (a.x, a.y, a.w, a.h);
                    let m = a.minscale;
                    a.set_scale(m);
                    a.rescale();
                } else {
                    a.w = a.old.2;
                    a.h = a.old.3;
                    if a.follow {
                        a.x = bx.wrapping_sub(a.w / 2);
                        a.y = by.wrapping_sub(a.h / 2);
                    } else {
                        a.x = a.old.0;
                        a.y = a.old.1;
                    }
                    let s = fdiv(W << 16, a.w);
                    a.set_scale(s);
                }
            }
            b'f' => {
                a.follow = !a.follow;
                a.oldloc = None;
                msg = Some(self.d.text(if a.follow { "follow mode on" } else { "follow mode off" }));
            }
            b'g' => {
                a.grid = !a.grid;
                msg = Some(self.d.text(if a.grid { "grid on" } else { "grid off" }));
            }
            b'm' => {
                msg = Some(format!("{} {}", self.d.text("marked spot"), a.marknum));
                a.marks[a.marknum] = Some((a.x.wrapping_add(a.w / 2), a.y.wrapping_add(a.h / 2)));
                a.marknum = (a.marknum + 1) % 10;
            }
            b'c' => {
                a.marks = [None; 10];
                a.marknum = 0;
                msg = Some(self.d.text("marks cleared"));
            }
            _ => used = false,
        }
        if let Some(m) = msg {
            self.players[self.am.plr].message = Some(m);
        }
        if self.deathmatch == 0 {
            let c = &self.d.cheats["map cheat"];
            let a = &mut self.am;
            if a.cheatpos < c.len() && c[a.cheatpos] == key {
                a.cheatpos += 1;
                if a.cheatpos == c.len() {
                    a.cheatpos = 0;
                    a.cheat = (a.cheat + 1) % 3;
                    used = false;
                }
            } else {
                a.cheatpos = 0;
            }
        }
        used
    }
    pub fn am_ticker(&mut self) {
        if !self.am.active {
            return;
        }
        let b = self.am_body();
        let a = &mut self.am;
        if a.follow && a.oldloc != Some(b) {
            a.x = a.ftom(a.mtof(b.0)).wrapping_sub(a.w / 2);
            a.y = a.ftom(a.mtof(b.1)).wrapping_sub(a.h / 2);
            a.oldloc = Some(b);
        }
        if a.zoom != FU {
            let s = fmul(a.scale, a.zoom);
            let s = if s < a.minscale {
                a.minscale
            } else if s > a.maxscale {
                a.maxscale
            } else {
                s
            };
            a.set_scale(s);
            a.rescale();
        }
        if a.pan != (0, 0) {
            a.shift();
        }
    }
    pub fn am_draw(&mut self) {
        let a = &self.am;
        let mut scr = std::mem::take(&mut self.v.scr);
        scr[..(W * H) as usize].fill(0);
        let (x2, y2) = (a.x.wrapping_add(a.w), a.y.wrapping_add(a.h));
        if a.grid {
            let cell = 128 * FU;
            let first = |e: i32, o: i32| {
                let r = e.wrapping_sub(o) % cell;
                if r != 0 {
                    e.wrapping_add(cell - r)
                } else {
                    e
                }
            };
            let mut x = first(a.x, self.l.bmorgx);
            while x < x2 {
                a.line(&mut scr, (x, a.y), (x, y2), 104);
                x += cell;
            }
            let mut y = first(a.y, self.l.bmorgy);
            while y < y2 {
                a.line(&mut scr, (a.x, y), (x2, y), 104);
                y += cell;
            }
        }
        let allmap = self.players[a.plr].powers[PW_ALLMAP] != 0;
        for l in &self.l.lines {
            let col = if a.cheat == 0 && l.flags & ML_DONTDRAW != 0 {
                continue;
            } else if a.cheat == 0 && l.flags & ML_MAPPED == 0 {
                if !allmap {
                    continue;
                }
                99
            } else if l.back < 0 {
                176
            } else if l.special == 39 {
                184
            } else if l.flags & ML_SECRET != 0 {
                176
            } else {
                let (f, b) = (&self.l.sectors[l.front as usize], &self.l.sectors[l.back as usize]);
                if f.floor != b.floor {
                    64
                } else if f.ceil != b.ceil {
                    231
                } else if a.cheat != 0 {
                    96
                } else {
                    continue;
                }
            };
            a.line(&mut scr, l.v1, l.v2, col);
        }
        if !self.netgame {
            let m = self.players[a.plr].mo;
            if m >= 0 {
                let m = &self.mobjs[m as usize];
                let s: &[[i32; 4]] = if a.cheat != 0 { &CHEAT_ARROW } else { &ARROW };
                a.shape(&mut scr, s, m.angle, 209, m.x, m.y);
            }
        } else {
            for i in 0..4 {
                if !self.playeringame[i] || self.players[i].mo < 0 {
                    continue;
                }
                if self.deathmatch != 0 && !(self.opt.singledemo && self.demoplayback) && i != a.plr {
                    continue;
                }
                let col = if self.players[i].powers[PW_INVIS] != 0 { 246 } else { [112, 96, 64, 176][i] };
                let m = &self.mobjs[self.players[i].mo as usize];
                a.shape(&mut scr, &ARROW, m.angle, col, m.x, m.y);
            }
        }
        if a.cheat == 2 {
            for s in &self.l.sectors[..self.l.numsectors] {
                let mut t = s.things;
                while t >= 0 {
                    let m = &self.mobjs[t as usize];
                    a.shape(&mut scr, &THING, m.angle, 112, m.x, m.y);
                    t = m.snext;
                }
            }
        }
        scr[84 * 320 + 160] = 96;
        self.v.scr = scr;
        for i in 0..10 {
            if let Some((x, y)) = self.am.marks[i] {
                let (c, r) = self.am.at(x, y);
                if (0..=315).contains(&c) && (0..=162).contains(&r) {
                    self.draw(&format!("AMMNUM{i}"), c, r);
                }
            }
        }
    }
}
