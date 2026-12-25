//! The automap (chapter 10 §3).
use super::canvas::Canvas;
use crate::draw::gfx::Gfx;
use crate::draw::sight::Known;
use crate::game::*;

const W: i32 = 320;
const H: i32 = 168;
const MAXSCALE: i32 = 344064;

#[derive(Default)]
pub struct Automap {
    for_map: Option<(i32, i32)>,
    scale: i32,
    inv: i32,
    minscale: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    old: (i32, i32, i32, i32),
    lim: [i32; 4],
    marks: [Option<(i32, i32)>; 10],
    marknum: usize,
    nofollow: bool,
    grid: bool,
    pub overview: bool,
    pub cheat: i32,
    cheatpos: usize,
    last: Option<(i32, i32)>,
    pan: (i32, i32),
    zoom: i32,
    /// "automap hides the view", see §0.5
    pub hides: bool,
    /// the map was open in the last tic, and how it was closed
    pub was_open: bool,
}

/// Keys that the automap knows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AmKey {
    Right,
    Left,
    Up,
    Down,
    In,
    Out,
    Char(u8),
}

const ARROW: [[i32; 4]; 7] = [
    [-1048576, 0, 1198372, 0], [1198372, 0, 599186, 299593], [1198372, 0, 599186, -299593], [-1048576, 0, -1348168, 299593],
    [-1048576, 0, -1348168, -299593], [-748983, 0, -1048576, 299593], [-748983, 0, -1048576, -299593],
];
const CHEAT_ARROW: [[i32; 4]; 16] = [
    [-1048576, 0, 1198372, 0], [1198372, 0, 599186, 199728], [1198372, 0, 599186, -199728], [-1048576, 0, -1348168, 199728],
    [-1048576, 0, -1348168, -199728], [-748983, 0, -1048576, 199728], [-748983, 0, -1048576, -199728], [-599186, 0, -599186, -199728],
    [-599186, -199728, -399458, -199728], [-399458, -199728, -399458, 299593], [-199728, 0, -199728, -199728], [-199728, -199728, 0, -199728],
    [0, -199728, 0, 299593], [199728, 299593, 199728, -171196], [199728, -171196, 237177, -208645], [237177, -208645, 319565, -171196],
];
const THING: [[i32; 4]; 3] = [[-524288, -734000, 1048576, 0], [1048576, 0, -524288, 734000], [-524288, 734000, -524288, -734000]];

impl Automap {
    fn ftom(&self, n: i32) -> i32 {
        fmul(n << 16, self.inv)
    }
    fn mtof(&self, d: i32) -> i32 {
        fmul(d, self.scale) >> 16
    }
    fn player(g: &Game) -> usize {
        let n = if g.playeringame[g.consoleplayer] { g.consoleplayer } else { (0..4).find(|&n| g.playeringame[n]).unwrap_or(0) };
        g.players[n].mo
    }
    fn set_scale(&mut self, s: i32) {
        self.scale = s;
        self.inv = fdiv(FU, s);
    }
    fn rescale(&mut self) {
        self.x = self.x.wrapping_add(self.w / 2);
        self.y = self.y.wrapping_add(self.h / 2);
        self.w = self.ftom(W);
        self.h = self.ftom(H);
        self.x = self.x.wrapping_sub(self.w / 2);
        self.y = self.y.wrapping_sub(self.h / 2);
    }
    fn limit(&mut self) {
        let [x1, x2, y1, y2] = self.lim;
        let fit = |v: i32, half: i32, lo: i32, hi: i32| {
            let c = v.wrapping_add(half);
            if c > hi { hi - half } else if c < lo { lo - half } else { v }
        };
        self.x = fit(self.x, self.w / 2, x1, x2);
        self.y = fit(self.y, self.h / 2, y1, y2);
    }
    pub fn open(&mut self, g: &mut Game) {
        g.automap_open = true;
        self.was_open = true;
        self.hides = true;
        if self.for_map != Some((g.episode, g.map)) {
            self.for_map = Some((g.episode, g.map));
            self.marks = [None; 10];
            self.marknum = 0;
            let (mut x1, mut x2, mut y1, mut y2) = (MAXINT, -MAXINT, MAXINT, -MAXINT);
            // the points in the order of the file; lines hold all that matter
            for l in &g.lines {
                for (x, y) in [(l.x1, l.y1), (l.x2, l.y2)] {
                    x1 = x1.min(x);
                    x2 = x2.max(x);
                    y1 = y1.min(y);
                    y2 = y2.max(y);
                }
            }
            self.lim = [x1, x2, y1, y2];
            self.minscale = fdiv(W << 16, x2.wrapping_sub(x1)).min(fdiv(H << 16, y2.wrapping_sub(y1)));
            let s = fdiv(self.minscale, 45875);
            self.set_scale(if s > MAXSCALE { self.minscale } else { s });
        }
        self.pan = (0, 0);
        self.zoom = 0;
        self.last = None;
        self.w = self.ftom(W);
        self.h = self.ftom(H);
        let o = &g.mo[Self::player(g)];
        self.x = o.x.wrapping_sub(self.w / 2);
        self.y = o.y.wrapping_sub(self.h / 2);
        self.limit();
        self.old = (self.x, self.y, self.w, self.h);
    }
    /// A key goes down while the map is open. True if it was used up.
    pub fn key(&mut self, g: &mut Game, k: AmKey, raw: u8) -> bool {
        let me = g.consoleplayer;
        let mut used = true;
        match k {
            AmKey::Right | AmKey::Left | AmKey::Up | AmKey::Down if self.nofollow => {
                let d = self.ftom(4);
                match k {
                    AmKey::Right => self.pan.0 = d,
                    AmKey::Left => self.pan.0 = -d,
                    AmKey::Up => self.pan.1 = d,
                    _ => self.pan.1 = -d,
                }
            }
            AmKey::In => self.zoom = 66846,
            AmKey::Out => self.zoom = 64250,
            AmKey::Char(b'0') => {
                self.overview = !self.overview;
                if self.overview {
                    self.old = (self.x, self.y, self.w, self.h);
                    self.set_scale(self.minscale);
                    self.rescale();
                } else {
                    self.w = self.old.2;
                    self.h = self.old.3;
                    if self.nofollow {
                        self.x = self.old.0;
                        self.y = self.old.1;
                    } else {
                        let o = &g.mo[Self::player(g)];
                        self.x = o.x.wrapping_sub(self.w / 2);
                        self.y = o.y.wrapping_sub(self.h / 2);
                    }
                    self.set_scale(fdiv(W << 16, self.w));
                }
            }
            AmKey::Char(b'f') => {
                self.nofollow = !self.nofollow;
                self.last = None;
                g.players[me].message = Some(g.text(if self.nofollow { "follow mode off" } else { "follow mode on" }));
            }
            AmKey::Char(b'g') => {
                self.grid = !self.grid;
                g.players[me].message = Some(g.text(if self.grid { "grid on" } else { "grid off" }));
            }
            AmKey::Char(b'm') => {
                g.players[me].message = Some(format!("{} {}", g.text("marked spot"), self.marknum));
                self.marks[self.marknum] = Some((self.x.wrapping_add(self.w / 2), self.y.wrapping_add(self.h / 2)));
                self.marknum = (self.marknum + 1) % 10;
            }
            AmKey::Char(b'c') => {
                self.marks = [None; 10];
                self.marknum = 0;
                g.players[me].message = Some(g.text("marks cleared"));
            }
            _ => used = false,
        }
        if self.cheat_key(g, raw) {
            used = false;
        }
        used
    }
    pub fn cheat_key(&mut self, g: &Game, raw: u8) -> bool {
        if g.deathmatch != 0 {
            return false;
        }
        let Some(&want) = g.pat.map_cheat.get(self.cheatpos) else { return false };
        if raw == want {
            self.cheatpos += 1;
        } else {
            self.cheatpos = 0;
        }
        if self.cheatpos == g.pat.map_cheat.len() {
            self.cheatpos = 0;
            self.cheat = (self.cheat + 1) % 3;
            return true;
        }
        false
    }
    pub fn key_up(&mut self, k: AmKey) {
        match k {
            AmKey::Right | AmKey::Left if self.nofollow => self.pan.0 = 0,
            AmKey::Up | AmKey::Down if self.nofollow => self.pan.1 = 0,
            AmKey::In | AmKey::Out => self.zoom = 0,
            _ => {}
        }
    }
    pub fn tic(&mut self, g: &Game) {
        if !g.automap_open {
            return;
        }
        if !self.nofollow {
            let o = &g.mo[Self::player(g)];
            if self.last != Some((o.x, o.y)) {
                let snap = |v: i32| self.ftom(self.mtof(v));
                let (x, y) = (snap(o.x).wrapping_sub(self.w / 2), snap(o.y).wrapping_sub(self.h / 2));
                self.x = x;
                self.y = y;
                self.last = Some((o.x, o.y));
            }
        }
        if self.zoom != 0 {
            let s = fmul(self.scale, self.zoom);
            self.set_scale(if s < self.minscale { self.minscale } else { s.min(MAXSCALE) });
            self.rescale();
        }
        if self.pan != (0, 0) {
            self.nofollow = true;
            self.last = None;
            self.x = self.x.wrapping_add(self.pan.0);
            self.y = self.y.wrapping_add(self.pan.1);
            self.limit();
        }
    }

    fn line(&self, cv: &mut Canvas, l: [i32; 4], c: u8) {
        let [x1, y1, x2, y2] = l;
        let (r, t) = (self.x.wrapping_add(self.w), self.y.wrapping_add(self.h));
        if (y1 > t && y2 > t) || (y1 < self.y && y2 < self.y) || (x1 < self.x && x2 < self.x) || (x1 > r && x2 > r) {
            return;
        }
        let cx = |x: i32| self.mtof(x.wrapping_sub(self.x));
        let cy = |y: i32| H - self.mtof(y.wrapping_sub(self.y));
        let (mut a, mut b) = ((cx(x1), cy(y1)), (cx(x2), cy(y2)));
        let code = |p: (i32, i32)| (if p.1 < 0 { 1 } else if p.1 >= H { 2 } else { 0 }) | if p.0 < 0 { 4 } else if p.0 >= W { 8 } else { 0 };
        loop {
            let (ca, cb) = (code(a), code(b));
            if ca & cb != 0 {
                return;
            }
            if ca | cb == 0 {
                break;
            }
            let o = if ca != 0 { ca } else { cb };
            let (dx, dy) = ((b.0 - a.0) as i64, (b.1 - a.1) as i64);
            let p = if o & 1 != 0 {
                (a.0 + (dx * a.1 as i64 / (a.1 - b.1) as i64) as i32, 0)
            } else if o & 2 != 0 {
                (a.0 + (dx * (a.1 - H) as i64 / (a.1 - b.1) as i64) as i32, H - 1)
            } else if o & 8 != 0 {
                (W - 1, a.1 + (dy * (W - 1 - a.0) as i64 / dx) as i32)
            } else {
                (0, a.1 + (dy * -(a.0 as i64) / dx) as i32)
            };
            if ca != 0 {
                a = p;
            } else {
                b = p;
            }
        }
        let (ax, ay) = (2 * (b.0 - a.0).abs(), 2 * (b.1 - a.1).abs());
        let (sx, sy) = (if b.0 < a.0 { -1 } else { 1 }, if b.1 < a.1 { -1 } else { 1 });
        let (mut x, mut y) = a;
        if ax > ay {
            let mut d = ay - ax / 2;
            loop {
                cv.put(x, y, c);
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
                cv.put(x, y, c);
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
    fn shape(&self, cv: &mut Canvas, s: &[[i32; 4]], o: &Mobj, c: u8) {
        let turn = |x: i32, y: i32| {
            let (x, y) = if o.angle != 0 {
                let (cs, sn) = (cos(o.angle), sin(o.angle));
                (fmul(x, cs).wrapping_sub(fmul(y, sn)), fmul(x, sn).wrapping_add(fmul(y, cs)))
            } else {
                (x, y)
            };
            (x.wrapping_add(o.x), y.wrapping_add(o.y))
        };
        for l in s {
            let (a, b) = (turn(l[0], l[1]), turn(l[2], l[3]));
            self.line(cv, [a.0, a.1, b.0, b.1], c);
        }
    }

    pub fn draw(&self, cv: &mut Canvas, gfx: &Gfx, g: &Game, known: Option<&Known>) {
        for y in 0..H {
            for x in 0..W {
                cv.put(x, y, 0);
            }
        }
        let me = g.consoleplayer;
        let all = g.players[me].powers[PW_ALLMAP] != 0;
        // the painted squares that the player knows
        if let Some(k) = known {
            for py in 0..H {
                let wy = self.y.wrapping_add(self.ftom(H - 1 - py)).wrapping_add(self.inv / 2);
                for px in 0..W {
                    let wx = self.x.wrapping_add(self.ftom(px)).wrapping_add(self.inv / 2);
                    if let Some(i) = g.paint.index(wx >> 20, wy >> 20) {
                        let s = g.paint.sq[i];
                        if s != 0 && (all || self.cheat != 0 || k.square_known(me, i)) {
                            cv.put(px, py, if s == 1 { 216 } else { 201 });
                        }
                    }
                }
            }
        }
        if self.grid {
            let b = 128 << 16;
            let (r, t) = (self.x.wrapping_add(self.w), self.y.wrapping_add(self.h));
            for (from, org, end, vert) in [(self.x, g.bmaporgx, r, true), (self.y, g.bmaporgy, t, false)] {
                let m = from.wrapping_sub(org) % b;
                let mut v = if m != 0 { from + (b - m) } else { from };
                while v < end {
                    self.line(cv, if vert { [v, self.y, v, t] } else { [self.x, v, r, v] }, 104);
                    v += b;
                }
            }
        }
        for l in &g.lines {
            let c = if self.cheat == 0 && l.flags & ML_DONTDRAW != 0 {
                continue;
            } else if self.cheat == 0 && l.flags & ML_MAPPED == 0 {
                if !all {
                    continue;
                }
                99
            } else if l.back == NONE {
                176
            } else if l.special == 39 {
                184
            } else if l.flags & ML_SECRET != 0 {
                176
            } else {
                let (f, b) = (&g.sectors[l.front], &g.sectors[l.back]);
                if f.floor != b.floor { 64 } else if f.ceil != b.ceil { 231 } else if self.cheat != 0 { 96 } else { continue }
            };
            self.line(cv, [l.x1, l.y1, l.x2, l.y2], c);
        }
        if !g.netgame {
            let o = &g.mo[Self::player(g)];
            if self.cheat != 0 {
                self.shape(cv, &CHEAT_ARROW, o, 209);
            } else {
                self.shape(cv, &ARROW, o, 209);
            }
        } else {
            for n in 0..4 {
                if !g.playeringame[n] || (g.deathmatch != 0 && !g.demo.recording && n != me) {
                    continue;
                }
                let c = if g.players[n].powers[PW_INVIS] != 0 { 246 } else { [112, 96, 64, 176][n] };
                self.shape(cv, &ARROW, &g.mo[g.players[n].mo], c);
            }
        }
        if self.cheat == 2 {
            for s in &g.sectors[..g.numsectors] {
                let mut m = s.things;
                while m != NONE {
                    self.shape(cv, &THING, &g.mo[m], 112);
                    m = g.mo[m].snext;
                }
            }
        }
        cv.put(160, 84, 96);
        for (i, m) in self.marks.iter().enumerate() {
            if let Some((x, y)) = m {
                let (x, y) = (self.mtof(x.wrapping_sub(self.x)), H - self.mtof(y.wrapping_sub(self.y)));
                if (0..=315).contains(&x) && (0..=162).contains(&y) {
                    cv.named(gfx, &format!("AMMNUM{i}"), x, y);
                }
            }
        }
    }
}
