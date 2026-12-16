//! Automap (spec/10 10.3).
use crate::game::Game;
use crate::input::{Cheat, *};
use crate::math::*;
use crate::tables::*;
use crate::types::*;

const FW: i32 = 320;
const FH: i32 = 168;
const ZOOMIN: i32 = 66846;
const ZOOMOUT: i32 = 64250;
const R: i32 = 8 * 16 * FRACUNIT / 7;
type Shape = &'static [[i32; 4]];

const ARROW: Shape = &[
    [-R + R / 8, 0, R, 0],
    [R, 0, R - R / 2, R / 4],
    [R, 0, R - R / 2, -R / 4],
    [-R + R / 8, 0, -R - R / 8, R / 4],
    [-R + R / 8, 0, -R - R / 8, -R / 4],
    [-R + 3 * R / 8, 0, -R + R / 8, R / 4],
    [-R + 3 * R / 8, 0, -R + R / 8, -R / 4],
];
const CHEAT_ARROW: Shape = &[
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
const THING: Shape = &[[-32768, -45875, 65536, 0], [65536, 0, -32768, 45875], [-32768, 45875, -32768, -45875]];

pub struct Am {
    pub active: bool,
    stopped: bool,
    last: (i32, i32),
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    old: [i32; 4],
    oldloc: (i32, i32),
    pan: (i32, i32),
    mtof: i32,
    ftom: i32,
    mtof_mul: i32,
    ftom_mul: i32,
    min: (i32, i32),
    max: (i32, i32),
    min_scale: i32,
    max_scale: i32,
    follow: bool,
    grid: bool,
    cheating: i32,
    big: bool,
    marks: [Option<(i32, i32)>; 10],
    marknum: usize,
    plr: usize,
    cheat: Cheat,
}

impl Default for Am {
    fn default() -> Am {
        Am {
            active: false,
            stopped: true,
            last: (-1, -1),
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            old: [0; 4],
            oldloc: (i32::MAX, 0),
            pan: (0, 0),
            mtof: 13107,
            ftom: 0,
            mtof_mul: FRACUNIT,
            ftom_mul: FRACUNIT,
            min: (0, 0),
            max: (0, 0),
            min_scale: 0,
            max_scale: 0,
            follow: true,
            grid: false,
            cheating: 0,
            big: false,
            marks: [None; 10],
            marknum: 0,
            plr: 0,
            cheat: Cheat::new(b"iddt", 0),
        }
    }
}

impl Am {
    fn ftom(&self, x: i32) -> i32 {
        fixed_mul(x << 16, self.ftom)
    }
    fn mtof(&self, x: i32) -> i32 {
        fixed_mul(x, self.mtof) >> 16
    }
    fn cx(&self, x: i32) -> i32 {
        self.mtof(x - self.x)
    }
    fn cy(&self, y: i32) -> i32 {
        FH - self.mtof(y - self.y)
    }
    fn set_scale(&mut self, s: i32) {
        self.mtof = s;
        self.ftom = fixed_div(FRACUNIT, s);
    }
    fn activate_scale(&mut self) {
        self.x += self.w / 2;
        self.y += self.h / 2;
        self.w = self.ftom(FW);
        self.h = self.ftom(FH);
        self.x -= self.w / 2;
        self.y -= self.h / 2;
    }
    fn change_window_loc(&mut self) {
        if self.pan != (0, 0) {
            self.follow = false;
            self.oldloc.0 = i32::MAX;
        }
        self.x += self.pan.0;
        self.y += self.pan.1;
        self.x = (self.x + self.w / 2).min(self.max.0).max(self.min.0) - self.w / 2;
        self.y = (self.y + self.h / 2).min(self.max.1).max(self.min.1) - self.h / 2;
    }

    /// AM_clipMline
    fn clip(&self, l: [i32; 4]) -> Option<[i32; 4]> {
        let my = |y: i32| if y > self.y + self.h { 8 } else if y < self.y { 4 } else { 0 };
        let mx = |x: i32| if x < self.x { 1 } else if x > self.x + self.w { 2 } else { 0 };
        let (o1, o2) = (my(l[1]), my(l[3]));
        if o1 & o2 != 0 || (o1 | mx(l[0])) & (o2 | mx(l[2])) != 0 {
            return None;
        }
        let code = |p: (i32, i32)| {
            (if p.1 < 0 { 8 } else if p.1 >= FH { 4 } else { 0 })
                | (if p.0 < 0 { 1 } else if p.0 >= FW { 2 } else { 0 })
        };
        let mut a = (self.cx(l[0]), self.cy(l[1]));
        let mut b = (self.cx(l[2]), self.cy(l[3]));
        let (mut o1, mut o2) = (code(a), code(b));
        while o1 | o2 != 0 {
            if o1 & o2 != 0 {
                return None;
            }
            let out = if o1 != 0 { o1 } else { o2 };
            let dx = b.0 - a.0;
            let t = if out & 8 != 0 {
                (a.0 + (dx * a.1) / (a.1 - b.1), 0)
            } else if out & 4 != 0 {
                (a.0 + (dx * (a.1 - FH)) / (a.1 - b.1), FH - 1)
            } else if out & 2 != 0 {
                (FW - 1, a.1 + ((b.1 - a.1) * (FW - 1 - a.0)) / dx)
            } else {
                (0, a.1 + ((b.1 - a.1) * -a.0) / dx)
            };
            if out == o1 {
                a = t;
                o1 = code(a);
            } else {
                b = t;
                o2 = code(b);
            }
        }
        Some([a.0, a.1, b.0, b.1])
    }

    fn line(&self, s: &mut [u8], l: [i32; 4], color: u8) {
        let Some([ax, ay, bx, by]) = self.clip(l) else { return };
        let (dx, dy) = (bx - ax, by - ay);
        let (ax2, ay2) = (2 * dx.abs(), 2 * dy.abs());
        let (sx, sy) = (if dx < 0 { -1 } else { 1 }, if dy < 0 { -1 } else { 1 });
        let (mut x, mut y) = (ax, ay);
        let mut d = if ax2 > ay2 { ay2 - ax2 / 2 } else { ax2 - ay2 / 2 };
        loop {
            s[(y * FW + x) as usize] = color;
            if ax2 > ay2 {
                if x == bx {
                    return;
                }
                if d >= 0 {
                    y += sy;
                    d -= ax2;
                }
                x += sx;
                d += ay2;
            } else {
                if y == by {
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

    #[allow(clippy::too_many_arguments)]
    fn shape(&self, s: &mut [u8], lines: Shape, scale: i32, angle: u32, color: u8, x: i32, y: i32) {
        let a = (angle >> 19) as usize;
        let tr = |px: i32, py: i32| {
            let (mut px, mut py) = (px, py);
            if scale != 0 {
                (px, py) = (fixed_mul(scale, px), fixed_mul(scale, py));
            }
            if angle != 0 {
                (px, py) = (
                    fixed_mul(px, finecosine(a)) - fixed_mul(py, finesine(a)),
                    fixed_mul(px, finesine(a)) + fixed_mul(py, finecosine(a)),
                );
            }
            (px + x, py + y)
        };
        for l in lines {
            let (a, b) = (tr(l[0], l[1]), tr(l[2], l[3]));
            self.line(s, [a.0, a.1, b.0, b.1], color);
        }
    }
}

impl Game {
    pub fn am_stop(&mut self) {
        self.am.active = false;
        self.am.stopped = true;
        // the original's malformed "exited" event reaches the cheats as key 1
        self.st_key(1);
    }

    fn am_start(&mut self) {
        if !self.am.stopped {
            self.am_stop();
        }
        let a = &mut self.am;
        a.stopped = false;
        if a.last != (self.gamemap, self.gameepisode) {
            a.last = (self.gamemap, self.gameepisode);
            a.marks = [None; 10];
            a.marknum = 0;
            a.min = (i32::MAX, i32::MAX);
            a.max = (-i32::MAX, -i32::MAX);
            for &(x, y) in &self.vertexes {
                if x < a.min.0 {
                    a.min.0 = x;
                } else if x > a.max.0 {
                    a.max.0 = x;
                }
                if y < a.min.1 {
                    a.min.1 = y;
                } else if y > a.max.1 {
                    a.max.1 = y;
                }
            }
            a.min_scale = fixed_div(FW << 16, a.max.0 - a.min.0).min(fixed_div(FH << 16, a.max.1 - a.min.1));
            a.max_scale = fixed_div(FH << 16, 32 * FRACUNIT);
            let s = fixed_div(a.min_scale, 45875);
            a.set_scale(if s > a.max_scale { a.min_scale } else { s });
        }
        a.active = true;
        a.oldloc.0 = i32::MAX;
        a.pan = (0, 0);
        a.mtof_mul = FRACUNIT;
        a.ftom_mul = FRACUNIT;
        a.w = a.ftom(FW);
        a.h = a.ftom(FH);
        a.plr = if self.playeringame[self.consoleplayer] {
            self.consoleplayer
        } else {
            self.playeringame.iter().position(|&p| p).unwrap_or(0)
        };
        let mo = &self.mo[self.players[a.plr].mo];
        a.x = mo.x - a.w / 2;
        a.y = mo.y - a.h / 2;
        a.change_window_loc();
        a.old = [a.x, a.y, a.w, a.h];
        self.st.firsttime = true;
    }

    /// AM_Responder for a key press
    pub fn am_key(&mut self, key: u8) -> bool {
        if !self.am.active {
            if key == KEY_TAB {
                self.am_start();
                return true;
            }
            return false;
        }
        let pn = self.am.plr;
        let mut eaten = true;
        let a = &mut self.am;
        let step = a.ftom(4);
        match key {
            KEY_RIGHT if !a.follow => a.pan.0 = step,
            KEY_LEFT if !a.follow => a.pan.0 = -step,
            KEY_UP if !a.follow => a.pan.1 = step,
            KEY_DOWN if !a.follow => a.pan.1 = -step,
            b'-' => (a.mtof_mul, a.ftom_mul) = (ZOOMOUT, ZOOMIN),
            b'=' => (a.mtof_mul, a.ftom_mul) = (ZOOMIN, ZOOMOUT),
            KEY_TAB => {
                a.big = false;
                self.am_stop();
            }
            b'0' => {
                a.big = !a.big;
                if a.big {
                    a.old = [a.x, a.y, a.w, a.h];
                    a.set_scale(a.min_scale);
                    a.activate_scale();
                } else {
                    [_, _, a.w, a.h] = a.old;
                    if a.follow {
                        let mo = &self.mo[self.players[pn].mo];
                        (a.x, a.y) = (mo.x - a.w / 2, mo.y - a.h / 2);
                    } else {
                        [a.x, a.y, ..] = a.old;
                    }
                    a.set_scale(fixed_div(FW << 16, a.w));
                }
            }
            b'f' => {
                a.follow = !a.follow;
                a.oldloc.0 = i32::MAX;
                let on = a.follow;
                self.msg(pn, if on { "AMSTR_FOLLOWON" } else { "AMSTR_FOLLOWOFF" });
            }
            b'g' => {
                a.grid = !a.grid;
                let on = a.grid;
                self.msg(pn, if on { "AMSTR_GRIDON" } else { "AMSTR_GRIDOFF" });
            }
            b'm' => {
                let n = a.marknum;
                a.marks[n] = Some((a.x + a.w / 2, a.y + a.h / 2));
                a.marknum = (n + 1) % 10;
                let s = format!("{} {n}", self.strings["AMSTR_MARKEDSPOT"]);
                self.players[pn].message = Some(s);
            }
            b'c' => {
                a.marks = [None; 10];
                a.marknum = 0;
                self.msg(pn, "AMSTR_MARKSCLEARED");
            }
            _ => eaten = false,
        }
        if (self.deathmatch == 0 || self.ver <= Ver::V18) && self.am.cheat.check(key) {
            eaten = false;
            self.am.cheating = (self.am.cheating + 1) % 3;
        }
        eaten
    }

    pub fn am_keyup(&mut self, key: u8) {
        let a = &mut self.am;
        if !a.active {
            return;
        }
        match key {
            KEY_RIGHT | KEY_LEFT if !a.follow => a.pan.0 = 0,
            KEY_UP | KEY_DOWN if !a.follow => a.pan.1 = 0,
            b'-' | b'=' => (a.mtof_mul, a.ftom_mul) = (FRACUNIT, FRACUNIT),
            _ => {}
        }
    }

    pub fn am_ticker(&mut self) {
        let a = &mut self.am;
        if !a.active {
            return;
        }
        if a.follow {
            let mo = &self.mo[self.players[a.plr].mo];
            if a.oldloc != (mo.x, mo.y) {
                a.x = a.ftom(a.mtof(mo.x)) - a.w / 2;
                a.y = a.ftom(a.mtof(mo.y)) - a.h / 2;
                a.oldloc = (mo.x, mo.y);
            }
        }
        if a.ftom_mul != FRACUNIT {
            let s = fixed_mul(a.mtof, a.mtof_mul).max(a.min_scale).min(a.max_scale);
            a.set_scale(s);
            a.activate_scale();
        }
        if a.pan != (0, 0) {
            a.change_window_loc();
        }
    }

    pub fn am_drawer(&mut self) {
        let mut s = std::mem::take(&mut self.v.screen);
        let a = &self.am;
        s[..(FW * FH) as usize].fill(0);
        if a.grid {
            const B: i32 = 128 << 16;
            let first = |p: i32, org: i32| if (p - org) % B != 0 { p + B - (p - org) % B } else { p };
            let mut x = first(a.x, self.bmaporgx);
            while x < a.x + a.w {
                a.line(&mut s, [x, a.y, x, a.y + a.h], 104);
                x += B;
            }
            let mut y = first(a.y, self.bmaporgy);
            while y < a.y + a.h {
                a.line(&mut s, [a.x, y, a.x + a.w, y], 104);
                y += B;
            }
        }
        let cheat = a.cheating != 0;
        let allmap = self.players[a.plr].powers[PW_ALLMAP] != 0;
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
            a.line(&mut s, [l.v1.0, l.v1.1, l.v2.0, l.v2.1], color);
        }
        if !self.netgame {
            let mo = &self.mo[self.players[a.plr].mo];
            a.shape(&mut s, if cheat { CHEAT_ARROW } else { ARROW }, 0, mo.angle, 209, mo.x, mo.y);
        } else {
            for i in 0..4 {
                if !self.playeringame[i] || (self.deathmatch != 0 && !self.singledemo && i != a.plr) {
                    continue;
                }
                let p = &self.players[i];
                let color = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { [112, 96, 64, 176][i] };
                let mo = &self.mo[p.mo];
                a.shape(&mut s, ARROW, 0, mo.angle, color, mo.x, mo.y);
            }
        }
        if a.cheating == 2 {
            for sec in &self.sectors {
                let mut t = sec.thinglist;
                while t != NIL {
                    let m = &self.mo[t];
                    a.shape(&mut s, THING, 16 << 16, m.angle, 112, m.x, m.y);
                    t = m.snext;
                }
            }
        }
        s[(FW * (FH + 1) / 2) as usize] = 96;
        for (i, m) in a.marks.iter().enumerate() {
            let Some((x, y)) = m else { continue };
            let (x, y) = (a.cx(*x), a.cy(*y));
            if (0..=FW - 5).contains(&x) && (0..=FH - 6).contains(&y) {
                crate::video::draw_patch(&mut s, self.wad.get(&format!("AMMNUM{i}")), x, y, false);
            }
        }
        self.v.screen = s;
    }
}
