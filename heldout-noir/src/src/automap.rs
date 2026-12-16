//! Automap (spec 10 §10.3).
use crate::fixed::*;
use crate::game::*;
use crate::video::*;

const FW: i32 = 320;
const FH: i32 = 168;
const FU: i32 = FRACUNIT;
const ZOOMIN: i32 = 66846;
const ZOOMOUT: i32 = 64250;
const MAX_SCALE: i32 = 344064;
const NOLOC: (i32, i32) = (i32::MAX, 0);

pub struct Automap {
    last: (i32, i32),
    pos: (i32, i32),
    size: (i32, i32),
    old: (i32, i32, i32, i32),
    min: (i32, i32),
    max: (i32, i32),
    min_scale: i32,
    mtof: i32,
    ftom: i32,
    zoom: i32,
    pan: (i32, i32),
    oldloc: (i32, i32),
    follow: bool,
    grid: bool,
    big: bool,
    cheating: i32,
    marks: [Option<(i32, i32)>; 10],
    marknum: usize,
}
impl Default for Automap {
    fn default() -> Self {
        Automap {
            last: (-1, -1), pos: (0, 0), size: (0, 0), old: (0, 0, 0, 0), min: (0, 0), max: (0, 0), min_scale: 0, mtof: 13107,
            ftom: 0, zoom: FU, pan: (0, 0), oldloc: NOLOC, follow: true, grid: false, big: false, cheating: 0,
            marks: [None; 10], marknum: 0,
        }
    }
}

pub const KEY_TAB: i32 = 9;
pub const KEY_RIGHT: i32 = 0xAE;
pub const KEY_LEFT: i32 = 0xAC;
pub const KEY_UP: i32 = 0xAD;
pub const KEY_DOWN: i32 = 0xAF;

impl Automap {
    fn to_f(&self, x: i32) -> i32 {
        fmul(x, self.mtof) >> 16
    }
    fn to_m(&self, x: i32) -> i32 {
        fmul(x << 16, self.ftom)
    }
    fn cx(&self, x: i32) -> i32 {
        self.to_f(x - self.pos.0)
    }
    fn cy(&self, y: i32) -> i32 {
        FH - self.to_f(y - self.pos.1)
    }
    fn set_scale(&mut self, s: i32) {
        self.mtof = s;
        self.ftom = fdiv(FU, s);
    }
    fn activate_scale(&mut self) {
        let c = (self.pos.0 + self.size.0 / 2, self.pos.1 + self.size.1 / 2);
        self.size = (self.to_m(FW), self.to_m(FH));
        self.pos = (c.0 - self.size.0 / 2, c.1 - self.size.1 / 2);
    }
    fn change_loc(&mut self) {
        if self.pan != (0, 0) {
            self.follow = false;
            self.oldloc = NOLOC;
        }
        let fix = |m: i32, w: i32, lo: i32, hi: i32| {
            if m + w / 2 > hi {
                hi - w / 2
            } else if m + w / 2 < lo {
                lo - w / 2
            } else {
                m
            }
        };
        self.pos.0 = fix(self.pos.0 + self.pan.0, self.size.0, self.min.0, self.max.0);
        self.pos.1 = fix(self.pos.1 + self.pan.1, self.size.1, self.min.1, self.max.1);
    }

    /// AM_clipMline + AM_drawFline
    fn line(&self, fb: &mut [u8], a: (i32, i32), b: (i32, i32), color: u8) {
        let (x2, y2) = (self.pos.0 + self.size.0, self.pos.1 + self.size.1);
        let oy = |y: i32| if y > y2 { 8 } else if y < self.pos.1 { 4 } else { 0 };
        let ox = |x: i32| if x < self.pos.0 { 1 } else if x > x2 { 2 } else { 0 };
        if oy(a.1) & oy(b.1) != 0 || (oy(a.1) | ox(a.0)) & (oy(b.1) | ox(b.0)) != 0 {
            return;
        }
        let mut fa = (self.cx(a.0), self.cy(a.1));
        let mut f2 = (self.cx(b.0), self.cy(b.1));
        let code = |p: (i32, i32)| {
            (if p.1 < 0 { 8 } else if p.1 >= FH { 4 } else { 0 }) | if p.0 < 0 { 1 } else if p.0 >= FW { 2 } else { 0 }
        };
        let (mut o1, mut o2) = (code(fa), code(f2));
        while o1 | o2 != 0 {
            if o1 & o2 != 0 {
                return;
            }
            let o = if o1 != 0 { o1 } else { o2 };
            let (dx, dy) = (f2.0 - fa.0, f2.1 - fa.1);
            let t = if o & 8 != 0 {
                (fa.0 + (dx * fa.1) / -dy, 0)
            } else if o & 4 != 0 {
                (fa.0 + (dx * (fa.1 - FH)) / -dy, FH - 1)
            } else if o & 2 != 0 {
                (FW - 1, fa.1 + (dy * (FW - 1 - fa.0)) / dx)
            } else {
                (0, fa.1 + (dy * -fa.0) / dx)
            };
            if o == o1 {
                fa = t;
                o1 = code(fa);
            } else {
                f2 = t;
                o2 = code(f2);
            }
        }
        let (dx, dy) = (f2.0 - fa.0, f2.1 - fa.1);
        let (ax, sx) = (2 * dx.abs(), if dx < 0 { -1 } else { 1 });
        let (ay, sy) = (2 * dy.abs(), if dy < 0 { -1 } else { 1 });
        let (mut x, mut y) = fa;
        let mut d = if ax > ay { ay - ax / 2 } else { ax - ay / 2 };
        loop {
            fb[(y * FW + x) as usize] = color;
            if ax > ay {
                if x == f2.0 {
                    return;
                }
                if d >= 0 {
                    y += sy;
                    d -= ax;
                }
                x += sx;
                d += ay;
            } else {
                if y == f2.1 {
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

    fn shape(&self, fb: &mut [u8], lines: &[[i32; 4]], scale: i32, angle: u32, color: u8, x: i32, y: i32) {
        let f = angle >> 19;
        let pt = |mut px: i32, mut py: i32| {
            if scale != 0 {
                px = fmul(scale, px);
                py = fmul(scale, py);
            }
            if angle != 0 {
                (px, py) =
                    (fmul(px, finecosine(f)) - fmul(py, finesine(f)), fmul(px, finesine(f)) + fmul(py, finecosine(f)));
            }
            (px + x, py + y)
        };
        for l in lines {
            self.line(fb, pt(l[0], l[1]), pt(l[2], l[3]), color);
        }
    }
}

const R: i32 = (8 * 16 * FU) / 7;
#[rustfmt::skip]
const ARROW: [[i32; 4]; 7] = [
    [-R+R/8,0, R,0], [R,0, R-R/2,R/4], [R,0, R-R/2,-R/4], [-R+R/8,0, -R-R/8,R/4], [-R+R/8,0, -R-R/8,-R/4],
    [-R+3*R/8,0, -R+R/8,R/4], [-R+3*R/8,0, -R+R/8,-R/4],
];
#[rustfmt::skip]
const CHEAT_ARROW: [[i32; 4]; 16] = [
    [-R+R/8,0, R,0], [R,0, R-R/2,R/6], [R,0, R-R/2,-R/6], [-R+R/8,0, -R-R/8,R/6], [-R+R/8,0, -R-R/8,-R/6],
    [-R+3*R/8,0, -R+R/8,R/6], [-R+3*R/8,0, -R+R/8,-R/6], [-R/2,0, -R/2,-R/6], [-R/2,-R/6, -R/2+R/6,-R/6],
    [-R/2+R/6,-R/6, -R/2+R/6,R/4], [-R/6,0, -R/6,-R/6], [-R/6,-R/6, 0,-R/6], [0,-R/6, 0,R/4], [R/6,R/4, R/6,-R/7],
    [R/6,-R/7, R/6+R/32,-R/7-R/32], [R/6+R/32,-R/7-R/32, R/6+R/10,-R/7],
];
const TRIANGLE: [[i32; 4]; 3] = [[-32768, -45875, 65536, 0], [65536, 0, -32768, 45875], [-32768, 45875, -32768, -45875]];

impl Game {
    fn am_player(&self) -> (i32, i32) {
        let m = &self.mo[self.players[self.consoleplayer].mo];
        (m.x, m.y)
    }

    pub fn am_start(&mut self) {
        let p = self.am_player();
        let a = &mut self.am;
        if a.last != (self.gamemap, self.gameepisode) {
            a.last = (self.gamemap, self.gameepisode);
            a.marks = [None; 10];
            a.marknum = 0;
            a.min = (i32::MAX, i32::MAX);
            a.max = (-i32::MAX, -i32::MAX);
            for &(x, y) in &self.vertexes {
                if x < a.min.0 {
                    a.min.0 = x
                } else if x > a.max.0 {
                    a.max.0 = x
                }
                if y < a.min.1 {
                    a.min.1 = y
                } else if y > a.max.1 {
                    a.max.1 = y
                }
            }
            a.min_scale = fdiv(FW << 16, a.max.0 - a.min.0).min(fdiv(FH << 16, a.max.1 - a.min.1));
            let s = fdiv(a.min_scale, 45875);
            a.set_scale(if s > MAX_SCALE { a.min_scale } else { s });
        }
        self.automapactive = true;
        a.oldloc = NOLOC;
        a.pan = (0, 0);
        a.zoom = FU;
        a.size = (a.to_m(FW), a.to_m(FH));
        a.pos = (p.0 - a.size.0 / 2, p.1 - a.size.1 / 2);
        a.change_loc();
        a.old = (a.pos.0, a.pos.1, a.size.0, a.size.1);
        self.st.firsttime = true;
    }

    pub fn am_stop(&mut self) {
        self.automapactive = false;
    }

    /// AM_Responder; returns true when the key was eaten.
    pub fn am_key(&mut self, key: i32, down: bool) -> bool {
        if !self.automapactive {
            if down && key == KEY_TAB {
                self.am_start();
                self.viewactive = false;
                return true;
            }
            return false;
        }
        let p = self.am_player();
        let a = &mut self.am;
        if !down {
            match key {
                KEY_RIGHT | KEY_LEFT if !a.follow => a.pan.0 = 0,
                KEY_UP | KEY_DOWN if !a.follow => a.pan.1 = 0,
                0x2D | 0x3D => a.zoom = FU,
                _ => {}
            }
            return false;
        }
        let step = a.to_m(4);
        let mut msg = None;
        match key {
            KEY_RIGHT | KEY_LEFT | KEY_UP | KEY_DOWN => {
                if a.follow {
                    return false;
                }
                match key {
                    KEY_RIGHT => a.pan.0 = step,
                    KEY_LEFT => a.pan.0 = -step,
                    KEY_UP => a.pan.1 = step,
                    _ => a.pan.1 = -step,
                }
            }
            0x2D => a.zoom = ZOOMOUT,
            0x3D => a.zoom = ZOOMIN,
            KEY_TAB => {
                a.big = false;
                self.viewactive = true;
                self.am_stop();
                return true;
            }
            0x30 => {
                a.big = !a.big;
                if a.big {
                    a.old = (a.pos.0, a.pos.1, a.size.0, a.size.1);
                    a.set_scale(a.min_scale);
                    a.activate_scale();
                } else {
                    a.size = (a.old.2, a.old.3);
                    a.pos = if a.follow { (p.0 - a.size.0 / 2, p.1 - a.size.1 / 2) } else { (a.old.0, a.old.1) };
                    a.set_scale(fdiv(FW << 16, a.size.0));
                }
            }
            0x66 => {
                a.follow = !a.follow;
                a.oldloc = NOLOC;
                msg = Some(if a.follow { "AMSTR_FOLLOWON" } else { "AMSTR_FOLLOWOFF" });
            }
            0x67 => {
                a.grid = !a.grid;
                msg = Some(if a.grid { "AMSTR_GRIDON" } else { "AMSTR_GRIDOFF" });
            }
            0x6D => {
                let n = a.marknum;
                a.marks[n] = Some((a.pos.0 + a.size.0 / 2, a.pos.1 + a.size.1 / 2));
                a.marknum = (n + 1) % 10;
                self.players[self.consoleplayer].message = Some(format!("{} {}", self.text("AMSTR_MARKEDSPOT"), n));
            }
            0x63 => {
                a.marks = [None; 10];
                a.marknum = 0;
                msg = Some("AMSTR_MARKSCLEARED");
            }
            _ => return false,
        }
        if let Some(m) = msg {
            self.players[self.consoleplayer].message = Some(self.text(m));
        }
        true
    }

    pub fn am_cheat(&mut self) {
        self.am.cheating = (self.am.cheating + 1) % 3;
    }

    pub fn am_ticker(&mut self) {
        if !self.automapactive {
            return;
        }
        let p = self.am_player();
        let a = &mut self.am;
        if a.follow && a.oldloc != p {
            a.pos = (a.to_m(a.to_f(p.0)) - a.size.0 / 2, a.to_m(a.to_f(p.1)) - a.size.1 / 2);
            a.oldloc = p;
        }
        if a.zoom != FU {
            let s = fmul(a.mtof, a.zoom).clamp(a.min_scale, MAX_SCALE);
            a.set_scale(s);
            a.activate_scale();
        }
        if a.pan != (0, 0) {
            a.change_loc();
        }
    }

    pub fn am_drawer(&mut self, v: &mut Video) {
        let a = &self.am;
        let fb = &mut v.screens[0];
        fb[..(FW * FH) as usize].fill(0);
        let end = (a.pos.0 + a.size.0, a.pos.1 + a.size.1);
        if a.grid {
            let b = 128 << 16;
            let first = |s: i32, org: i32| if (s - org) % b != 0 { s + b - (s - org) % b } else { s };
            let mut x = first(a.pos.0, self.bmaporgx);
            while x < end.0 {
                a.line(fb, (x, a.pos.1), (x, end.1), 104);
                x += b;
            }
            let mut y = first(a.pos.1, self.bmaporgy);
            while y < end.1 {
                a.line(fb, (a.pos.0, y), (end.0, y), 104);
                y += b;
            }
        }
        let cheat = a.cheating != 0;
        let allmap = self.players[self.consoleplayer].powers[PW_ALLMAP] != 0;
        for l in &self.lines {
            let hidden = l.flags & ML_DONTDRAW != 0;
            let color = if cheat || l.flags & ML_MAPPED != 0 {
                if hidden && !cheat {
                    continue;
                }
                if l.back == NIL {
                    176
                } else {
                    let (f, b) = (&self.sectors[l.front], &self.sectors[l.back]);
                    if l.special == 39 {
                        184
                    } else if l.flags & ML_SECRET != 0 {
                        176
                    } else if b.floorheight != f.floorheight {
                        64
                    } else if b.ceilingheight != f.ceilingheight {
                        231
                    } else if cheat {
                        96
                    } else {
                        continue;
                    }
                }
            } else if allmap && !hidden {
                99
            } else {
                continue;
            };
            a.line(fb, (l.x1, l.y1), (l.x2, l.y2), color);
        }
        for i in 0..4 {
            let p = &self.players[i];
            let me = i == self.consoleplayer;
            if !self.playeringame[i] || (!me && (!self.netgame || self.deathmatch != 0 && !self.singledemo)) {
                continue;
            }
            let m = &self.mo[p.mo];
            let (shape, color): (&[[i32; 4]], u8) = if !self.netgame {
                (if cheat { &CHEAT_ARROW } else { &ARROW }, 209)
            } else {
                (&ARROW, if p.powers[PW_INVISIBILITY] != 0 { 246 } else { [112, 96, 64, 176][i] })
            };
            a.shape(fb, shape, 0, m.angle, color, m.x, m.y);
        }
        if a.cheating == 2 {
            for s in &self.sectors {
                let mut t = s.thinglist;
                while t != NIL {
                    let m = &self.mo[t];
                    a.shape(fb, &TRIANGLE, 16 << 16, m.angle, 112, m.x, m.y);
                    t = m.snext;
                }
            }
        }
        fb[27040] = 96;
        for (i, m) in a.marks.iter().enumerate() {
            if let Some((x, y)) = *m {
                let (fx, fy) = (a.cx(x), a.cy(y));
                if fx >= 0 && fx <= FW - 5 && fy >= 0 && fy <= FH - 6 {
                    v.patch(fx, fy, 0, self.res.wad.lump(&format!("AMMNUM{}", i)));
                }
            }
        }
    }
}
