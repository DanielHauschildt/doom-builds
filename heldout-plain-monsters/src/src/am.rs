//! Automap (spec/10 §10.3).
use crate::fixed::*;
use crate::game::*;

const FW: i32 = 320;
const FH: i32 = 168;
const ZOOMIN: i32 = 66846;
const ZOOMOUT: i32 = 64250;
const R: i32 = 8 * (16 << 16) / 7;
type L = [(i32, i32); 2];
const ARROW: [L; 7] = [
    [(-R + R / 8, 0), (R, 0)],
    [(R, 0), (R - R / 2, R / 4)],
    [(R, 0), (R - R / 2, -R / 4)],
    [(-R + R / 8, 0), (-R - R / 8, R / 4)],
    [(-R + R / 8, 0), (-R - R / 8, -R / 4)],
    [(-R + 3 * R / 8, 0), (-R + R / 8, R / 4)],
    [(-R + 3 * R / 8, 0), (-R + R / 8, -R / 4)],
];
const CHEAT_ARROW: [L; 16] = [
    [(-R + R / 8, 0), (R, 0)],
    [(R, 0), (R - R / 2, R / 6)],
    [(R, 0), (R - R / 2, -R / 6)],
    [(-R + R / 8, 0), (-R - R / 8, R / 6)],
    [(-R + R / 8, 0), (-R - R / 8, -R / 6)],
    [(-R + 3 * R / 8, 0), (-R + R / 8, R / 6)],
    [(-R + 3 * R / 8, 0), (-R + R / 8, -R / 6)],
    [(-R / 2, 0), (-R / 2, -R / 6)],
    [(-R / 2, -R / 6), (-R / 2 + R / 6, -R / 6)],
    [(-R / 2 + R / 6, -R / 6), (-R / 2 + R / 6, R / 4)],
    [(-R / 6, 0), (-R / 6, -R / 6)],
    [(-R / 6, -R / 6), (0, -R / 6)],
    [(0, -R / 6), (0, R / 4)],
    [(R / 6, R / 4), (R / 6, -R / 7)],
    [(R / 6, -R / 7), (R / 6 + R / 32, -R / 7 - R / 32)],
    [(R / 6 + R / 32, -R / 7 - R / 32), (R / 6 + R / 10, -R / 7)],
];
const THING: [L; 3] =
    [[(-32768, -45875), (65536, 0)], [(65536, 0), (-32768, 45875)], [(-32768, 45875), (-32768, -45875)]];

pub struct Automap {
    m: [i32; 4], // x, y, w, h of the map window
    m2: (i32, i32),
    min: (i32, i32),
    max: (i32, i32),
    min_scale: i32,
    max_scale: i32,
    mtof: i32,
    ftom: i32,
    zoom: (i32, i32), // mtof, ftom multipliers
    pan: (i32, i32),
    oldloc: Option<(i32, i32)>,
    saved: [i32; 4],
    follow: bool,
    grid: bool,
    big: bool,
    cheating: i32,
    cheat_pos: usize,
    marks: [Option<(i32, i32)>; 10],
    marknum: usize,
    level: (i32, i32),
    plr: usize,
}
impl Default for Automap {
    fn default() -> Automap {
        Automap {
            m: [0; 4],
            m2: (0, 0),
            min: (0, 0),
            max: (0, 0),
            min_scale: 0,
            max_scale: 0,
            mtof: 13107,
            ftom: fixed_div(FRACUNIT, 13107),
            zoom: (FRACUNIT, FRACUNIT),
            pan: (0, 0),
            oldloc: None,
            saved: [0; 4],
            follow: true,
            grid: false,
            big: false,
            cheating: 0,
            cheat_pos: 0,
            marks: [None; 10],
            marknum: 0,
            level: (-1, -1),
            plr: 0,
        }
    }
}
impl Automap {
    fn ftom(&self, x: i32) -> i32 {
        fixed_mul(x << 16, self.ftom)
    }
    fn mtof(&self, x: i32) -> i32 {
        fixed_mul(x, self.mtof) >> 16
    }
    fn set_scale(&mut self, s: i32) {
        self.mtof = s;
        self.ftom = fixed_div(FRACUNIT, s);
    }
    fn update2(&mut self) {
        self.m2 = (self.m[0] + self.m[2], self.m[1] + self.m[3]);
    }
    fn activate_scale(&mut self) {
        self.m[0] += self.m[2] / 2;
        self.m[1] += self.m[3] / 2;
        self.m[2] = self.ftom(FW);
        self.m[3] = self.ftom(FH);
        self.m[0] -= self.m[2] / 2;
        self.m[1] -= self.m[3] / 2;
        self.update2();
    }
    fn change_loc(&mut self) {
        if self.pan != (0, 0) {
            self.follow = false;
            self.oldloc = None;
        }
        let pan = [self.pan.0, self.pan.1];
        let (min, max) = ([self.min.0, self.min.1], [self.max.0, self.max.1]);
        for k in 0..2 {
            self.m[k] += pan[k];
            let half = self.m[k + 2] / 2;
            if self.m[k] + half > max[k] {
                self.m[k] = max[k] - half;
            } else if self.m[k] + half < min[k] {
                self.m[k] = min[k] - half;
            }
        }
        self.update2();
    }
    fn to_screen(&self, p: (i32, i32)) -> (i32, i32) {
        (self.mtof(p.0 - self.m[0]), FH - self.mtof(p.1 - self.m[1]))
    }
    /// AM_clipMline + AM_drawFline
    fn line(&self, scr: &mut [u8], a: (i32, i32), b: (i32, i32), color: u8) {
        const LEFT: i32 = 1;
        const RIGHT: i32 = 2;
        const BOTTOM: i32 = 4;
        const TOP: i32 = 8;
        let sel = |c: bool, v: i32, d: bool, w: i32| if c { v } else if d { w } else { 0 };
        let mc = |p: (i32, i32)| {
            (sel(p.1 > self.m2.1, TOP, p.1 < self.m[1], BOTTOM), sel(p.0 < self.m[0], LEFT, p.0 > self.m2.0, RIGHT))
        };
        let (o1, o2) = (mc(a), mc(b));
        if o1.0 & o2.0 != 0 || (o1.0 | o1.1) & (o2.0 | o2.1) != 0 {
            return;
        }
        let (mut fa, mut fb) = (self.to_screen(a), self.to_screen(b));
        let oc = |p: (i32, i32)| sel(p.1 < 0, TOP, p.1 >= FH, BOTTOM) | sel(p.0 < 0, LEFT, p.0 >= FW, RIGHT);
        let (mut o1, mut o2) = (oc(fa), oc(fb));
        if o1 & o2 != 0 {
            return;
        }
        while o1 | o2 != 0 {
            let out = if o1 != 0 { o1 } else { o2 };
            let (dx, dy) = (fb.0 - fa.0, fb.1 - fa.1);
            let t = if out & TOP != 0 {
                (fa.0 + dx * fa.1 / -dy, 0)
            } else if out & BOTTOM != 0 {
                (fa.0 + dx * (fa.1 - FH) / -dy, FH - 1)
            } else if out & RIGHT != 0 {
                (FW - 1, fa.1 + dy * (FW - 1 - fa.0) / dx)
            } else {
                (0, fa.1 + dy * -fa.0 / dx)
            };
            if out == o1 {
                fa = t;
                o1 = oc(fa);
            } else {
                fb = t;
                o2 = oc(fb);
            }
            if o1 & o2 != 0 {
                return;
            }
        }
        let (dx, dy) = (fb.0 - fa.0, fb.1 - fa.1);
        let (ax, ay) = (2 * dx.abs(), 2 * dy.abs());
        let (sx, sy) = (if dx < 0 { -1 } else { 1 }, if dy < 0 { -1 } else { 1 });
        let (mut x, mut y) = fa;
        let steep = ax <= ay;
        let mut d = if steep { ax - ay / 2 } else { ay - ax / 2 };
        loop {
            scr[(y * FW + x) as usize] = color;
            if if steep { y == fb.1 } else { x == fb.0 } {
                return;
            }
            if steep {
                if d >= 0 {
                    x += sx;
                    d -= ay;
                }
                y += sy;
                d += ax;
            } else {
                if d >= 0 {
                    y += sy;
                    d -= ax;
                }
                x += sx;
                d += ay;
            }
        }
    }
    fn character(&self, scr: &mut [u8], lines: &[L], scale: i32, angle: u32, color: u8, x: i32, y: i32) {
        let t = |(mut px, mut py): (i32, i32)| {
            if scale != 0 {
                px = fixed_mul(scale, px);
                py = fixed_mul(scale, py);
            }
            if angle != 0 {
                (px, py) = (
                    fixed_mul(px, cos(angle)) - fixed_mul(py, sin(angle)),
                    fixed_mul(px, sin(angle)) + fixed_mul(py, cos(angle)),
                );
            }
            (px + x, py + y)
        };
        for l in lines {
            self.line(scr, t(l[0]), t(l[1]), color);
        }
    }
}

impl Game {
    fn am_mo_pos(&self) -> (i32, i32) {
        let m = &self.mobjs[self.players[self.am.plr].mo.unwrap()];
        (m.x, m.y)
    }
    fn am_start(&mut self) {
        if self.am.level != (self.gamemap, self.gameepisode) {
            self.am.level = (self.gamemap, self.gameepisode);
            let a = &mut self.am;
            a.marks = [None; 10];
            a.marknum = 0;
            let (mut lo, mut hi) = ([MAXINT; 2], [-MAXINT; 2]);
            for v in &self.vertexes {
                for (k, c) in [v.x, v.y].into_iter().enumerate() {
                    if c < lo[k] {
                        lo[k] = c
                    } else if c > hi[k] {
                        hi[k] = c
                    }
                }
            }
            a.min = (lo[0], lo[1]);
            a.max = (hi[0], hi[1]);
            a.min_scale = fixed_div(FW << 16, hi[0] - lo[0]).min(fixed_div(FH << 16, hi[1] - lo[1]));
            a.max_scale = fixed_div(FH << 16, 2 * (16 << 16));
            let s = fixed_div(a.min_scale, 45875);
            a.set_scale(if s > a.max_scale { a.min_scale } else { s });
        }
        self.automapactive = true;
        self.am.plr =
            if self.playeringame[self.consoleplayer] { self.consoleplayer } else { (0..4).find(|&i| self.playeringame[i]).unwrap_or(0) };
        let (x, y) = self.am_mo_pos();
        let a = &mut self.am;
        a.oldloc = None;
        a.pan = (0, 0);
        a.zoom = (FRACUNIT, FRACUNIT);
        a.m[2] = a.ftom(FW);
        a.m[3] = a.ftom(FH);
        a.m[0] = x - a.m[2] / 2;
        a.m[1] = y - a.m[3] / 2;
        a.change_loc();
        a.saved = a.m;
        self.st.refresh();
    }
    pub fn am_stop(&mut self) {
        self.automapactive = false;
        // The malformed "exited" event reaches the cheat matcher as key 1.
        self.st_responder(1);
    }
    /// Key press; true if eaten.
    pub fn am_keydown(&mut self, key: i32) -> bool {
        use crate::menu::*;
        if !self.automapactive {
            if key == KEY_TAB {
                self.am_start();
                self.viewactive = false;
                return true;
            }
            return false;
        }
        let cp = self.am.plr;
        let a = &mut self.am;
        let step = a.ftom(4);
        let mut rc = true;
        let mut msg = None;
        match key {
            KEY_RIGHTARROW | KEY_LEFTARROW | KEY_UPARROW | KEY_DOWNARROW if a.follow => rc = false,
            KEY_RIGHTARROW => a.pan.0 = step,
            KEY_LEFTARROW => a.pan.0 = -step,
            KEY_UPARROW => a.pan.1 = step,
            KEY_DOWNARROW => a.pan.1 = -step,
            45 => a.zoom = (ZOOMOUT, ZOOMIN),
            61 => a.zoom = (ZOOMIN, ZOOMOUT),
            KEY_TAB => {
                a.big = false;
                self.viewactive = true;
                self.am_stop();
            }
            48 => {
                a.big = !a.big;
                if a.big {
                    a.saved = a.m;
                    a.set_scale(a.min_scale);
                    a.activate_scale();
                } else {
                    let follow = a.follow;
                    let s = a.saved;
                    let (x, y) = self.am_mo_pos();
                    let a = &mut self.am;
                    a.m = if follow { [x - s[2] / 2, y - s[3] / 2, s[2], s[3]] } else { s };
                    a.update2();
                    a.set_scale(fixed_div(FW << 16, a.m[2]));
                }
            }
            0x66 => {
                a.follow = !a.follow;
                a.oldloc = None;
                msg = Some(if a.follow { "AMSTR_FOLLOWON" } else { "AMSTR_FOLLOWOFF" });
            }
            0x67 => {
                a.grid = !a.grid;
                msg = Some(if a.grid { "AMSTR_GRIDON" } else { "AMSTR_GRIDOFF" });
            }
            0x6d => {
                let n = a.marknum;
                a.marks[n] = Some((a.m[0] + a.m[2] / 2, a.m[1] + a.m[3] / 2));
                a.marknum = (n + 1) % 10;
                self.players[cp].message = Some(format!("{} {n}", self.string("AMSTR_MARKEDSPOT")));
            }
            0x63 => {
                a.marks = [None; 10];
                a.marknum = 0;
                msg = Some("AMSTR_MARKSCLEARED");
            }
            _ => rc = false,
        }
        if let Some(m) = msg {
            self.players[cp].message = Some(self.string(m));
        }
        if self.deathmatch == 0 {
            let a = &mut self.am;
            a.cheat_pos = if key == b"iddt"[a.cheat_pos] as i32 { a.cheat_pos + 1 } else { 0 };
            if a.cheat_pos == 4 {
                a.cheat_pos = 0;
                a.cheating = (a.cheating + 1) % 3;
                rc = false;
            }
        }
        rc
    }
    pub fn am_keyup(&mut self, key: i32) {
        use crate::menu::*;
        if !self.automapactive {
            return;
        }
        let a = &mut self.am;
        match key {
            KEY_RIGHTARROW | KEY_LEFTARROW if !a.follow => a.pan.0 = 0,
            KEY_UPARROW | KEY_DOWNARROW if !a.follow => a.pan.1 = 0,
            45 | 61 => a.zoom = (FRACUNIT, FRACUNIT),
            _ => {}
        }
    }
    pub fn am_ticker(&mut self) {
        if !self.automapactive {
            return;
        }
        let pos = self.am_mo_pos();
        let a = &mut self.am;
        if a.follow && a.oldloc != Some(pos) {
            a.m[0] = a.ftom(a.mtof(pos.0)) - a.m[2] / 2;
            a.m[1] = a.ftom(a.mtof(pos.1)) - a.m[3] / 2;
            a.update2();
            a.oldloc = Some(pos);
        }
        if a.zoom.1 != FRACUNIT {
            a.set_scale(fixed_mul(a.mtof, a.zoom.0));
            if a.mtof < a.min_scale {
                a.set_scale(a.min_scale);
            } else if a.mtof > a.max_scale {
                a.set_scale(a.max_scale);
            }
            a.activate_scale();
        }
        if a.pan != (0, 0) {
            a.change_loc();
        }
    }
    pub fn am_drawer(&mut self) {
        let mut scr = std::mem::take(&mut self.r.screens[0]);
        let a = &self.am;
        scr[..(FW * FH) as usize].fill(0);
        if a.grid {
            const B: i32 = 128 << 16;
            for (k, org) in [self.bmaporgx, self.bmaporgy].into_iter().enumerate() {
                let mut s = a.m[k];
                if (s - org) % B != 0 {
                    s += B - (s - org) % B;
                }
                while s < a.m[k] + a.m[k + 2] {
                    if k == 0 {
                        a.line(&mut scr, (s, a.m[1]), (s, a.m[1] + a.m[3]), 104);
                    } else {
                        a.line(&mut scr, (a.m[0], s), (a.m[0] + a.m[2], s), 104);
                    }
                    s += B;
                }
            }
        }
        let cheat = a.cheating != 0;
        for l in &self.lines {
            let color = if cheat || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && !cheat {
                    continue;
                }
                match l.back {
                    None => 176,
                    Some(b) => {
                        let (f, b) = (&self.sectors[l.front.unwrap()], &self.sectors[b]);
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
                }
            } else if self.players[a.plr].powers[PW_ALLMAP] != 0 && l.flags & ML_DONTDRAW == 0 {
                99
            } else {
                continue;
            };
            a.line(&mut scr, (l.v1.x, l.v1.y), (l.v2.x, l.v2.y), color);
        }
        if !self.netgame {
            let m = &self.mobjs[self.players[a.plr].mo.unwrap()];
            a.character(&mut scr, if cheat { &CHEAT_ARROW[..] } else { &ARROW[..] }, 0, m.angle, 209, m.x, m.y);
        } else {
            for i in 0..4 {
                if !self.playeringame[i] || (self.deathmatch != 0 && !self.singledemo && i != a.plr) {
                    continue;
                }
                let p = &self.players[i];
                let color = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { [112, 96, 64, 176][i] };
                let m = &self.mobjs[p.mo.unwrap()];
                a.character(&mut scr, &ARROW, 0, m.angle, color, m.x, m.y);
            }
        }
        if a.cheating == 2 {
            for s in &self.sectors {
                let mut t = s.thinglist;
                while let Some(i) = t {
                    let m = &self.mobjs[i];
                    a.character(&mut scr, &THING, 16 << 16, m.angle, 112, m.x, m.y);
                    t = m.snext;
                }
            }
        }
        scr[(FW * (FH + 1) / 2) as usize] = 96;
        let marks: Vec<_> = a.marks.iter().enumerate().filter_map(|(i, m)| m.map(|p| (i, a.to_screen(p)))).collect();
        self.r.screens[0] = scr;
        for (i, (x, y)) in marks {
            if x >= 0 && x <= FW - 5 && y >= 0 && y <= FH - 6 {
                self.draw(x, y, &format!("AMMNUM{i}"));
            }
        }
    }
}
