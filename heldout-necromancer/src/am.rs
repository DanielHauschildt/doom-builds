//! Automap (spec ch10 §10.3).
use crate::game::*;
use crate::input::*;
use crate::level::*;
use crate::math::*;

const FW: i32 = 320;
const FH: i32 = 168;
const ZOOMIN: i32 = 66846;
const ZOOMOUT: i32 = 64250;
const PLAYERRADIUS: i32 = 16 * FRACUNIT;
const R: i32 = 8 * PLAYERRADIUS / 7;

type Pt = (i32, i32);

pub struct Am {
    pub active: bool,
    stopped: bool,
    lastlevel: (i32, i32),
    m: Pt,
    size: Pt,
    m2: Pt,
    min: Pt,
    max: Pt,
    min_scale: i32,
    max_scale: i32,
    mtof: i32,
    ftom: i32,
    mtof_mul: i32,
    ftom_mul: i32,
    paninc: Pt,
    oldloc: Pt,
    old: [i32; 4],
    follow: bool,
    grid: bool,
    cheating: i32,
    big: bool,
    marks: [Option<Pt>; 10],
    markpoint: usize,
    plr: usize,
}

impl Default for Am {
    fn default() -> Self {
        Am {
            active: false,
            stopped: true,
            lastlevel: (-1, -1),
            m: (0, 0),
            size: (0, 0),
            m2: (0, 0),
            min: (0, 0),
            max: (0, 0),
            min_scale: 0,
            max_scale: 0,
            mtof: 13107,
            ftom: 0,
            mtof_mul: FRACUNIT,
            ftom_mul: FRACUNIT,
            paninc: (0, 0),
            oldloc: (0, 0),
            old: [0; 4],
            follow: true,
            grid: false,
            cheating: 0,
            big: false,
            marks: [None; 10],
            markpoint: 0,
            plr: 0,
        }
    }
}

const PLAYER_ARROW: [[i32; 4]; 7] = [
    [-R + R / 8, 0, R, 0],
    [R, 0, R - R / 2, R / 4],
    [R, 0, R - R / 2, -R / 4],
    [-R + R / 8, 0, -R - R / 8, R / 4],
    [-R + R / 8, 0, -R - R / 8, -R / 4],
    [-R + 3 * R / 8, 0, -R + R / 8, R / 4],
    [-R + 3 * R / 8, 0, -R + R / 8, -R / 4],
];
const CHEAT_ARROW: [[i32; 4]; 16] = [
    [-R + R / 8, 0, R, 0],
    [R, 0, R - R / 2, R / 6],
    [R, 0, R - R / 2, -R / 6],
    [-R + R / 8, 0, -R - R / 8, R / 6],
    [-R + R / 8, 0, -R - R / 8, -R / 6],
    [-R + 3 * R / 8, 0, -R + R / 8, R / 6],
    [-R + 3 * R / 8, 0, -R + R / 8, -R / 6],
    [-R / 2, 0, -R / 2, -R / 6],
    [-R / 2, -R / 6, -R / 2 + R / 6, -R / 6],
    [-R / 2 + R / 6, -R / 6, -R / 2 + R / 6, R / 4],
    [-R / 6, 0, -R / 6, -R / 6],
    [-R / 6, -R / 6, 0, -R / 6],
    [0, -R / 6, 0, R / 4],
    [R / 6, R / 4, R / 6, -R / 7],
    [R / 6, -R / 7, R / 6 + R / 32, -R / 7 - R / 32],
    [R / 6 + R / 32, -R / 7 - R / 32, R / 6 + R / 10, -R / 7],
];
const THING: [[i32; 4]; 3] =
    [[-32768, -45875, 65536, 0], [65536, 0, -32768, 45875], [-32768, 45875, -32768, -45875]];

impl Am {
    fn to_map(&self, x: i32) -> i32 {
        fmul(x << 16, self.ftom)
    }
    fn to_frame(&self, x: i32) -> i32 {
        fmul(x, self.mtof) >> 16
    }
    fn set_scale(&mut self, s: i32) {
        self.mtof = s;
        self.ftom = fdiv(FRACUNIT, s);
    }
    fn corner(&mut self) {
        self.m2 = (self.m.0 + self.size.0, self.m.1 + self.size.1);
    }
    /// AM_activateNewScale
    fn activate_scale(&mut self) {
        let c = (self.m.0 + self.size.0 / 2, self.m.1 + self.size.1 / 2);
        self.size = (self.to_map(FW), self.to_map(FH));
        self.m = (c.0 - self.size.0 / 2, c.1 - self.size.1 / 2);
        self.corner();
    }
    fn change_window_loc(&mut self) {
        if self.paninc != (0, 0) {
            self.follow = false;
            self.oldloc.0 = i32::MAX;
        }
        let clamp = |m: i32, w: i32, lo: i32, hi: i32| {
            if m + w / 2 > hi {
                hi - w / 2
            } else if m + w / 2 < lo {
                lo - w / 2
            } else {
                m
            }
        };
        self.m.0 = clamp(self.m.0 + self.paninc.0, self.size.0, self.min.0, self.max.0);
        self.m.1 = clamp(self.m.1 + self.paninc.1, self.size.1, self.min.1, self.max.1);
        self.corner();
    }

    /// AM_clipMline followed by AM_drawFline
    fn line(&self, scr: &mut [u8], a: Pt, b: Pt, color: u8) {
        const LEFT: i32 = 1;
        const RIGHT: i32 = 2;
        const BOTTOM: i32 = 4;
        const TOP: i32 = 8;
        let oy = |p: Pt| if p.1 > self.m2.1 { TOP } else if p.1 < self.m.1 { BOTTOM } else { 0 };
        let ox = |p: Pt| if p.0 < self.m.0 { LEFT } else if p.0 > self.m2.0 { RIGHT } else { 0 };
        let (mut o1, mut o2) = (oy(a), oy(b));
        if o1 & o2 != 0 {
            return;
        }
        o1 |= ox(a);
        o2 |= ox(b);
        if o1 & o2 != 0 {
            return;
        }
        let f = |p: Pt| (self.to_frame(p.0 - self.m.0), FH - self.to_frame(p.1 - self.m.1));
        let (mut fa, mut fb) = (f(a), f(b));
        let code = |p: Pt| {
            (if p.1 < 0 { TOP } else if p.1 >= FH { BOTTOM } else { 0 })
                | (if p.0 < 0 { LEFT } else if p.0 >= FW { RIGHT } else { 0 })
        };
        o1 = code(fa);
        o2 = code(fb);
        if o1 & o2 != 0 {
            return;
        }
        let div = |a: i32, b: i32| if b == 0 { 0 } else { a / b };
        while o1 | o2 != 0 {
            let out = if o1 != 0 { o1 } else { o2 };
            let t = if out & TOP != 0 {
                (fa.0 + div((fb.0 - fa.0) * fa.1, fa.1 - fb.1), 0)
            } else if out & BOTTOM != 0 {
                (fa.0 + div((fb.0 - fa.0) * (fa.1 - FH), fa.1 - fb.1), FH - 1)
            } else if out & RIGHT != 0 {
                (FW - 1, fa.1 + div((fb.1 - fa.1) * (FW - 1 - fa.0), fb.0 - fa.0))
            } else {
                (0, fa.1 + div((fb.1 - fa.1) * -fa.0, fb.0 - fa.0))
            };
            if out == o1 {
                fa = t;
                o1 = code(fa);
            } else {
                fb = t;
                o2 = code(fb);
            }
            if o1 & o2 != 0 {
                return;
            }
        }
        let (dx, dy) = (fb.0 - fa.0, fb.1 - fa.1);
        let (ax, ay) = (2 * dx.abs(), 2 * dy.abs());
        let (sx, sy) = (if dx < 0 { -1 } else { 1 }, if dy < 0 { -1 } else { 1 });
        let (mut x, mut y) = fa;
        let mut d = if ax > ay { ay - ax / 2 } else { ax - ay / 2 };
        loop {
            scr[(y * FW + x) as usize] = color;
            if ax > ay {
                if x == fb.0 {
                    return;
                }
                if d >= 0 {
                    y += sy;
                    d -= ax;
                }
                x += sx;
                d += ay;
            } else {
                if y == fb.1 {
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

    fn character(&self, scr: &mut [u8], lines: &[[i32; 4]], scale: i32, angle: u32, color: u8, at: Pt) {
        let f = fine(angle);
        let t = |mut x: i32, mut y: i32| {
            if scale != 0 {
                x = fmul(scale, x);
                y = fmul(scale, y);
            }
            if angle != 0 {
                (x, y) = (fmul(x, cos(f)) - fmul(y, sin(f)), fmul(x, sin(f)) + fmul(y, cos(f)));
            }
            (x + at.0, y + at.1)
        };
        for l in lines {
            self.line(scr, t(l[0], l[1]), t(l[2], l[3]), color);
        }
    }
}

impl Game {
    fn am_start(&mut self) {
        if !self.am.stopped {
            self.am_stop();
        }
        self.am.stopped = false;
        if self.am.lastlevel != (self.gamemap, self.gameepisode) {
            self.am.lastlevel = (self.gamemap, self.gameepisode);
            self.am_level_init();
        }
        let plr = if self.playeringame[self.consoleplayer] {
            self.consoleplayer
        } else {
            self.playeringame.iter().position(|&p| p).unwrap_or(0)
        };
        let mo = &self.mo[self.players[plr].mo];
        let a = &mut self.am;
        a.active = true;
        a.oldloc.0 = i32::MAX;
        a.paninc = (0, 0);
        a.mtof_mul = FRACUNIT;
        a.ftom_mul = FRACUNIT;
        a.size = (a.to_map(FW), a.to_map(FH));
        a.plr = plr;
        a.m = (mo.x - a.size.0 / 2, mo.y - a.size.1 / 2);
        a.change_window_loc();
        a.old = [a.m.0, a.m.1, a.size.0, a.size.1];
        self.st.firsttime = true; // AM_MSGENTERED
    }

    fn am_level_init(&mut self) {
        let a = &mut self.am;
        a.marks = [None; 10];
        a.markpoint = 0;
        a.min = (i32::MAX, i32::MAX);
        a.max = (-i32::MAX, -i32::MAX);
        for v in &self.lv.vertexes {
            if v.0 < a.min.0 {
                a.min.0 = v.0;
            } else if v.0 > a.max.0 {
                a.max.0 = v.0;
            }
            if v.1 < a.min.1 {
                a.min.1 = v.1;
            } else if v.1 > a.max.1 {
                a.max.1 = v.1;
            }
        }
        a.min_scale = fdiv(FW << 16, a.max.0 - a.min.0).min(fdiv(FH << 16, a.max.1 - a.min.1));
        a.max_scale = fdiv(FH << 16, 2 * PLAYERRADIUS);
        let s = fdiv(a.min_scale, 45875);
        a.set_scale(if s > a.max_scale { a.min_scale } else { s });
    }

    pub fn am_stop(&mut self) {
        self.am.active = false;
        self.am.stopped = true;
        // the original's malformed "exited" event arrives as a key press of code 1
        self.st_key(1);
    }

    fn am_message(&mut self, name: &str) {
        let s = self.s(name);
        self.players[self.am.plr].message = Some(s);
    }

    /// AM_Responder
    pub fn am_responder(&mut self, down: bool, key: u8) -> bool {
        if !self.am.active {
            if down && key == KEY_TAB {
                self.am_start();
                self.viewactive = false;
                return true;
            }
            return false;
        }
        let pan = match key {
            KEY_RIGHTARROW => Some((1, 0)),
            KEY_LEFTARROW => Some((-1, 0)),
            KEY_UPARROW => Some((0, 1)),
            KEY_DOWNARROW => Some((0, -1)),
            _ => None,
        };
        let a = &mut self.am;
        if !down {
            match (pan, key) {
                (Some(p), _) if !a.follow => {
                    if p.0 != 0 {
                        a.paninc.0 = 0;
                    } else {
                        a.paninc.1 = 0;
                    }
                }
                (_, b'-' | b'=') => {
                    a.mtof_mul = FRACUNIT;
                    a.ftom_mul = FRACUNIT;
                }
                _ => {}
            }
            return false;
        }
        let mut rc = true;
        match key {
            _ if pan.is_some() => {
                let p = pan.unwrap_or_default();
                if a.follow {
                    rc = false;
                } else if p.0 != 0 {
                    a.paninc.0 = p.0 * a.to_map(4);
                } else {
                    a.paninc.1 = p.1 * a.to_map(4);
                }
            }
            b'-' => {
                a.mtof_mul = ZOOMOUT;
                a.ftom_mul = ZOOMIN;
            }
            b'=' => {
                a.mtof_mul = ZOOMIN;
                a.ftom_mul = ZOOMOUT;
            }
            KEY_TAB => {
                a.big = false;
                self.viewactive = true;
                self.am_stop();
            }
            b'0' => {
                a.big = !a.big;
                if a.big {
                    a.old = [a.m.0, a.m.1, a.size.0, a.size.1];
                    a.set_scale(a.min_scale);
                    a.activate_scale();
                } else {
                    a.size = (a.old[2], a.old[3]);
                    if a.follow {
                        let mo = &self.mo[self.players[a.plr].mo];
                        a.m = (mo.x - a.size.0 / 2, mo.y - a.size.1 / 2);
                    } else {
                        a.m = (a.old[0], a.old[1]);
                    }
                    a.corner();
                    a.set_scale(fdiv(FW << 16, a.size.0));
                }
            }
            b'f' => {
                a.follow = !a.follow;
                a.oldloc.0 = i32::MAX;
                let n = if a.follow { "AMSTR_FOLLOWON" } else { "AMSTR_FOLLOWOFF" };
                self.am_message(n);
            }
            b'g' => {
                a.grid = !a.grid;
                let n = if a.grid { "AMSTR_GRIDON" } else { "AMSTR_GRIDOFF" };
                self.am_message(n);
            }
            b'm' => {
                let n = a.markpoint;
                a.marks[n] = Some((a.m.0 + a.size.0 / 2, a.m.1 + a.size.1 / 2));
                a.markpoint = (n + 1) % 10;
                let s = format!("{} {n}", self.s("AMSTR_MARKEDSPOT"));
                self.players[self.am.plr].message = Some(s);
            }
            b'c' => {
                a.marks = [None; 10];
                a.markpoint = 0;
                self.am_message("AMSTR_MARKSCLEARED");
            }
            _ => rc = false,
        }
        if (self.deathmatch == 0 || self.gameversion <= EXE_1_8) && self.st.cheats.amap.check(key) {
            rc = false;
            self.am.cheating = (self.am.cheating + 1) % 3;
        }
        rc
    }

    pub fn am_ticker(&mut self) {
        if !self.am.active {
            return;
        }
        let a = &mut self.am;
        if a.follow {
            let mo = &self.mo[self.players[a.plr].mo];
            if a.oldloc != (mo.x, mo.y) {
                a.m = (
                    a.to_map(a.to_frame(mo.x)) - a.size.0 / 2,
                    a.to_map(a.to_frame(mo.y)) - a.size.1 / 2,
                );
                a.corner();
                a.oldloc = (mo.x, mo.y);
            }
        }
        if a.ftom_mul != FRACUNIT {
            let s = fmul(a.mtof, a.mtof_mul);
            a.set_scale(s.clamp(a.min_scale, a.max_scale));
            a.activate_scale();
        }
        if a.paninc != (0, 0) {
            a.change_window_loc();
        }
    }

    pub fn am_drawer(&mut self) {
        let mut scr = std::mem::take(&mut self.vid.screens[0]);
        scr[..(FW * FH) as usize].fill(0);
        let a = &self.am;
        if a.grid {
            const B: i32 = 128 << 16;
            let first = |m: i32, org: i32| {
                let r = (m - org) % B;
                if r != 0 {
                    m + B - r
                } else {
                    m
                }
            };
            let mut x = first(a.m.0, self.lv.bmaporgx);
            while x < a.m2.0 {
                a.line(&mut scr, (x, a.m.1), (x, a.m2.1), 104);
                x += B;
            }
            let mut y = first(a.m.1, self.lv.bmaporgy);
            while y < a.m2.1 {
                a.line(&mut scr, (a.m.0, y), (a.m2.0, y), 104);
                y += B;
            }
        }
        let cheat = a.cheating != 0;
        for l in &self.lv.lines {
            let color = if cheat || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && !cheat {
                    continue;
                }
                if l.back == NIL {
                    176
                } else {
                    let (f, b) = (&self.lv.sectors[l.front], &self.lv.sectors[l.back]);
                    if l.special == 39 {
                        184
                    } else if l.flags & ML_SECRET != 0 {
                        176
                    } else if f.floorheight != b.floorheight {
                        64
                    } else if f.ceilingheight != b.ceilingheight {
                        231
                    } else if cheat {
                        96
                    } else {
                        continue;
                    }
                }
            } else if self.players[a.plr].powers[PW_ALLMAP] != 0 && l.flags & ML_DONTDRAW == 0 {
                99
            } else {
                continue;
            };
            a.line(&mut scr, l.v1, l.v2, color);
        }
        if !self.netgame {
            let mo = &self.mo[self.players[a.plr].mo];
            let shape: &[[i32; 4]] = if cheat { &CHEAT_ARROW } else { &PLAYER_ARROW };
            a.character(&mut scr, shape, 0, mo.angle, 209, (mo.x, mo.y));
        } else {
            for i in 0..4 {
                if !self.playeringame[i] || (self.deathmatch != 0 && !self.singledemo && i != a.plr) {
                    continue;
                }
                let p = &self.players[i];
                let mo = &self.mo[p.mo];
                let c = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { [112, 96, 64, 176][i] };
                a.character(&mut scr, &PLAYER_ARROW, 0, mo.angle, c, (mo.x, mo.y));
            }
        }
        if a.cheating == 2 {
            for s in &self.lv.sectors {
                let mut t = s.thinglist;
                while t != NIL {
                    let m = &self.mo[t];
                    a.character(&mut scr, &THING, 16 << 16, m.angle, 112, (m.x, m.y));
                    t = m.snext;
                }
            }
        }
        scr[(FW * (FH + 1) / 2) as usize] = 96;
        for (i, m) in a.marks.iter().enumerate() {
            if let Some(m) = m {
                let (x, y) = (a.to_frame(m.0 - a.m.0), FH - a.to_frame(m.1 - a.m.1));
                if (0..=FW - 5).contains(&x) && (0..=FH - 6).contains(&y) {
                    let d = self.wad.by_name(&format!("AMMNUM{i}"));
                    crate::video::draw_patch(&mut scr, d, x, y, false);
                }
            }
        }
        self.vid.screens[0] = scr;
    }
}
