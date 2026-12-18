//! Automap (10 §3).
use crate::app::Event;
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::input::*;

const F_W: i32 = 320;
const F_H: i32 = 168;
const M_ZOOMIN: Fixed = 66846;
const M_ZOOMOUT: Fixed = 64250;
const MAXINT: i32 = i32::MAX;

#[derive(Clone, Debug)]
pub struct AmData {
    pub stopped: bool,
    pub lastlevel: i32,
    pub lastepisode: i32,
    pub scale_mtof: Fixed,
    pub scale_ftom: Fixed,
    pub min_scale: Fixed,
    pub max_scale: Fixed,
    pub m_x: Fixed,
    pub m_y: Fixed,
    pub m_w: Fixed,
    pub m_h: Fixed,
    pub old: (Fixed, Fixed, Fixed, Fixed),
    pub min_x: Fixed,
    pub min_y: Fixed,
    pub max_x: Fixed,
    pub max_y: Fixed,
    pub follow: bool,
    pub grid: bool,
    pub cheating: i32,
    pub bigstate: bool,
    pub marks: [Option<(Fixed, Fixed)>; 10],
    pub markpointnum: usize,
    pub paninc: (Fixed, Fixed),
    pub mtof_zoommul: Fixed,
    pub ftom_zoommul: Fixed,
    pub oldloc: (Fixed, Fixed),
}

impl Default for AmData {
    fn default() -> Self {
        AmData {
            stopped: true, lastlevel: -1, lastepisode: -1, scale_mtof: 0x10000 / 5, scale_ftom: 0, min_scale: 0, max_scale: 0,
            m_x: 0, m_y: 0, m_w: 0, m_h: 0, old: (0, 0, 0, 0), min_x: 0, min_y: 0, max_x: 0, max_y: 0,
            follow: true, grid: false, cheating: 0, bigstate: false, marks: [None; 10], markpointnum: 0,
            paninc: (0, 0), mtof_zoommul: FRACUNIT, ftom_zoommul: FRACUNIT, oldloc: (MAXINT, 0),
        }
    }
}

const PLAYER_ARROW: [(i32, i32, i32, i32); 7] = [
    (-1048576, 0, 1198372, 0), (1198372, 0, 599186, 299593), (1198372, 0, 599186, -299593),
    (-1048576, 0, -1348168, 299593), (-1048576, 0, -1348168, -299593), (-748983, 0, -1048576, 299593), (-748983, 0, -1048576, -299593),
];
const CHEAT_ARROW: [(i32, i32, i32, i32); 16] = [
    (-1048576, 0, 1198372, 0), (1198372, 0, 599186, 199728), (1198372, 0, 599186, -199728), (-1048576, 0, -1348168, 199728),
    (-1048576, 0, -1348168, -199728), (-748983, 0, -1048576, 199728), (-748983, 0, -1048576, -199728), (-599186, 0, -599186, -199728),
    (-599186, -199728, -399458, -199728), (-399458, -199728, -399458, 299593), (-199728, 0, -199728, -199728), (-199728, -199728, 0, -199728),
    (0, -199728, 0, 299593), (199728, 299593, 199728, -171196), (199728, -171196, 237177, -208645), (237177, -208645, 319565, -171196),
];
const THING_TRIANGLE: [(i32, i32, i32, i32); 3] = [(-524288, -734000, 1048576, 0), (1048576, 0, -524288, 734000), (-524288, 734000, -524288, -734000)];

impl Game {
    fn am_player(&self) -> usize {
        if self.playeringame[self.consoleplayer] { return self.consoleplayer; }
        (0..MAXPLAYERS).find(|&i| self.playeringame[i]).unwrap_or(0)
    }
    fn am_plr_pos(&self) -> (Fixed, Fixed, Angle) {
        let p = self.am_player();
        match self.players[p].mo { Some(m) => (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].angle), None => (0, 0, 0) }
    }
    fn ftom(&self, x: i32) -> Fixed { fixed_mul(x << 16, self.ui.am.scale_ftom) }
    fn mtof(&self, x: Fixed) -> i32 { fixed_mul(x, self.ui.am.scale_mtof) >> 16 }
    fn cxmtof(&self, x: Fixed) -> i32 { self.mtof(x.wrapping_sub(self.ui.am.m_x)) }
    fn cymtof(&self, y: Fixed) -> i32 { F_H - self.mtof(y.wrapping_sub(self.ui.am.m_y)) }

    fn am_activate_new_scale(&mut self) {
        let a = &mut self.ui.am;
        a.m_x = a.m_x.wrapping_add(a.m_w / 2);
        a.m_y = a.m_y.wrapping_add(a.m_h / 2);
        let w = self.ftom(F_W);
        let h = self.ftom(F_H);
        let a = &mut self.ui.am;
        a.m_w = w;
        a.m_h = h;
        a.m_x = a.m_x.wrapping_sub(a.m_w / 2);
        a.m_y = a.m_y.wrapping_sub(a.m_h / 2);
    }

    fn am_min_out(&mut self) {
        self.ui.am.scale_mtof = self.ui.am.min_scale;
        self.ui.am.scale_ftom = fixed_div(FRACUNIT, self.ui.am.scale_mtof);
        self.am_activate_new_scale();
    }
    fn am_max_out(&mut self) {
        self.ui.am.scale_mtof = self.ui.am.max_scale;
        self.ui.am.scale_ftom = fixed_div(FRACUNIT, self.ui.am.scale_mtof);
        self.am_activate_new_scale();
    }

    fn am_change_window_loc(&mut self) {
        let a = &mut self.ui.am;
        if a.paninc.0 != 0 || a.paninc.1 != 0 {
            a.follow = false;
            a.oldloc.0 = MAXINT;
        }
        a.m_x = a.m_x.wrapping_add(a.paninc.0);
        a.m_y = a.m_y.wrapping_add(a.paninc.1);
        if a.m_x.wrapping_add(a.m_w / 2) > a.max_x { a.m_x = a.max_x - a.m_w / 2; }
        else if a.m_x.wrapping_add(a.m_w / 2) < a.min_x { a.m_x = a.min_x - a.m_w / 2; }
        if a.m_y.wrapping_add(a.m_h / 2) > a.max_y { a.m_y = a.max_y - a.m_h / 2; }
        else if a.m_y.wrapping_add(a.m_h / 2) < a.min_y { a.m_y = a.min_y - a.m_h / 2; }
    }

    fn am_level_init(&mut self) {
        self.ui.am.marks = [None; 10];
        self.ui.am.markpointnum = 0;
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (MAXINT, MAXINT, -MAXINT, -MAXINT);
        for v in &self.vertexes {
            if v.x < min_x { min_x = v.x; } else if v.x > max_x { max_x = v.x; }
            if v.y < min_y { min_y = v.y; } else if v.y > max_y { max_y = v.y; }
        }
        let max_w = max_x.wrapping_sub(min_x);
        let max_h = max_y.wrapping_sub(min_y);
        let a = fixed_div(F_W << FRACBITS, max_w);
        let b = fixed_div(F_H << FRACBITS, max_h);
        let am = &mut self.ui.am;
        am.min_x = min_x; am.min_y = min_y; am.max_x = max_x; am.max_y = max_y;
        am.min_scale = a.min(b);
        am.max_scale = 344064;
        am.scale_mtof = fixed_div(am.min_scale, 45875);
        if am.scale_mtof > am.max_scale { am.scale_mtof = am.min_scale; }
        am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
    }

    fn am_start(&mut self) {
        if !self.ui.am.stopped { self.am_stop(); }
        self.ui.am.stopped = false;
        if self.ui.am.lastlevel != self.gamemap || self.ui.am.lastepisode != self.gameepisode {
            self.am_level_init();
            self.ui.am.lastlevel = self.gamemap;
            self.ui.am.lastepisode = self.gameepisode;
        }
        self.automapactive = true;
        self.ui.am.oldloc.0 = MAXINT;
        self.ui.am.paninc = (0, 0);
        self.ui.am.ftom_zoommul = FRACUNIT;
        self.ui.am.mtof_zoommul = FRACUNIT;
        self.ui.am.m_w = self.ftom(F_W);
        self.ui.am.m_h = self.ftom(F_H);
        let (x, y, _) = self.am_plr_pos();
        self.ui.am.m_x = x.wrapping_sub(self.ui.am.m_w / 2);
        self.ui.am.m_y = y.wrapping_sub(self.ui.am.m_h / 2);
        self.am_change_window_loc();
        let a = &mut self.ui.am;
        a.old = (a.m_x, a.m_y, a.m_w, a.m_h);
        self.st_view_changed();
    }

    pub fn am_stop(&mut self) {
        self.automapactive = false;
        self.st_view_changed();
        self.ui.am.stopped = true;
        self.cheat_key_ascii(0);
    }

    pub fn am_ticker(&mut self) {
        if !self.automapactive { return; }
        if self.ui.am.follow {
            let (x, y, _) = self.am_plr_pos();
            if self.ui.am.oldloc != (x, y) {
                let mx = self.ftom(self.mtof(x)).wrapping_sub(self.ui.am.m_w / 2);
                let my = self.ftom(self.mtof(y)).wrapping_sub(self.ui.am.m_h / 2);
                self.ui.am.m_x = mx;
                self.ui.am.m_y = my;
                self.ui.am.oldloc = (x, y);
            }
        }
        if self.ui.am.ftom_zoommul != FRACUNIT {
            let a = &mut self.ui.am;
            a.scale_mtof = fixed_mul(a.scale_mtof, a.mtof_zoommul);
            a.scale_ftom = fixed_div(FRACUNIT, a.scale_mtof);
            if a.scale_mtof < a.min_scale { self.am_min_out(); }
            else if a.scale_mtof > a.max_scale { self.am_max_out(); }
            else { self.am_activate_new_scale(); }
        }
        if self.ui.am.paninc.0 != 0 || self.ui.am.paninc.1 != 0 { self.am_change_window_loc(); }
    }

    fn am_msg(&mut self, s: String) {
        let p = self.am_player();
        self.players[p].message = Some(s);
    }

    pub fn am_responder(&mut self, ev: Event) -> bool {
        if !self.automapactive {
            if let Event::KeyDown(SC_TAB) = ev {
                self.am_start();
                self.viewactive = false;
                return true;
            }
            return false;
        }
        match ev {
            Event::KeyDown(sc) => {
                let mut rc = true;
                let pan = self.ftom(4);
                match sc {
                    SC_RIGHT | SC_LEFT | SC_UP | SC_DOWN => {
                        if self.ui.am.follow { rc = false; } else {
                            match sc {
                                SC_RIGHT => self.ui.am.paninc.0 = pan,
                                SC_LEFT => self.ui.am.paninc.0 = -pan,
                                SC_UP => self.ui.am.paninc.1 = pan,
                                _ => self.ui.am.paninc.1 = -pan,
                            }
                        }
                    }
                    SC_MINUS => { self.ui.am.mtof_zoommul = M_ZOOMOUT; self.ui.am.ftom_zoommul = M_ZOOMIN; }
                    SC_EQUALS => { self.ui.am.mtof_zoommul = M_ZOOMIN; self.ui.am.ftom_zoommul = M_ZOOMOUT; }
                    SC_TAB => {
                        self.ui.am.bigstate = false;
                        self.viewactive = true;
                        self.am_stop();
                    }
                    11 => {
                        self.ui.am.bigstate = !self.ui.am.bigstate;
                        if self.ui.am.bigstate {
                            let a = &mut self.ui.am;
                            a.old = (a.m_x, a.m_y, a.m_w, a.m_h);
                            self.am_min_out();
                        } else {
                            let (ox, oy, ow, oh) = self.ui.am.old;
                            self.ui.am.m_w = ow;
                            self.ui.am.m_h = oh;
                            if !self.ui.am.follow { self.ui.am.m_x = ox; self.ui.am.m_y = oy; } else {
                                let (x, y, _) = self.am_plr_pos();
                                self.ui.am.m_x = x.wrapping_sub(ow / 2);
                                self.ui.am.m_y = y.wrapping_sub(oh / 2);
                            }
                            self.ui.am.scale_mtof = fixed_div(F_W << FRACBITS, self.ui.am.m_w);
                            self.ui.am.scale_ftom = fixed_div(FRACUNIT, self.ui.am.scale_mtof);
                        }
                    }
                    33 => {
                        self.ui.am.follow = !self.ui.am.follow;
                        self.ui.am.oldloc.0 = MAXINT;
                        let t = if self.ui.am.follow { T_FOLLOW_MODE_ON } else { T_FOLLOW_MODE_OFF };
                        self.am_msg(self.txt(t));
                    }
                    34 => {
                        self.ui.am.grid = !self.ui.am.grid;
                        let t = if self.ui.am.grid { T_GRID_ON } else { T_GRID_OFF };
                        self.am_msg(self.txt(t));
                    }
                    50 => {
                        let n = self.ui.am.markpointnum;
                        self.am_msg(format!("{} {}", self.txt(T_MARKED_SPOT), n));
                        let a = &mut self.ui.am;
                        a.marks[n] = Some((a.m_x.wrapping_add(a.m_w / 2), a.m_y.wrapping_add(a.m_h / 2)));
                        a.markpointnum = (n + 1) % 10;
                    }
                    46 => {
                        self.ui.am.marks = [None; 10];
                        self.ui.am.markpointnum = 0;
                        self.am_msg(self.txt(T_MARKS_CLEARED));
                    }
                    _ => rc = false,
                }
                if self.opts.deathmatch == 0 && self.cheat_check("Map cheat", scan_to_ascii(sc)).is_some() {
                    rc = false;
                    self.ui.am.cheating = (self.ui.am.cheating + 1) % 3;
                }
                rc
            }
            Event::KeyUp(sc) => {
                match sc {
                    SC_RIGHT | SC_LEFT => if !self.ui.am.follow { self.ui.am.paninc.0 = 0; },
                    SC_UP | SC_DOWN => if !self.ui.am.follow { self.ui.am.paninc.1 = 0; },
                    SC_MINUS | SC_EQUALS => { self.ui.am.mtof_zoommul = FRACUNIT; self.ui.am.ftom_zoommul = FRACUNIT; }
                    _ => {}
                }
                false
            }
            _ => false,
        }
    }

    // ---------------------------------------------------------- drawing
    fn am_draw_fline(&mut self, a: (i32, i32), b: (i32, i32), color: u8) {
        let dx = b.0 - a.0;
        let ax = 2 * dx.abs();
        let sx = if dx < 0 { -1 } else { 1 };
        let dy = b.1 - a.1;
        let ay = 2 * dy.abs();
        let sy = if dy < 0 { -1 } else { 1 };
        let (mut x, mut y) = a;
        let scr = &mut self.r.screen;
        let mut put = |x: i32, y: i32| { if x >= 0 && x < F_W && y >= 0 && y < F_H { scr[(y * 320 + x) as usize] = color; } };
        if ax > ay {
            let mut d = ay - ax / 2;
            loop {
                put(x, y);
                if x == b.0 { return; }
                if d >= 0 { y += sy; d -= ax; }
                x += sx;
                d += ay;
            }
        } else {
            let mut d = ax - ay / 2;
            loop {
                put(x, y);
                if y == b.1 { return; }
                if d >= 0 { x += sx; d -= ay; }
                y += sy;
                d += ax;
            }
        }
    }

    fn am_draw_mline(&mut self, a: (Fixed, Fixed), b: (Fixed, Fixed), color: u8) {
        const TOP: i32 = 8;
        const BOTTOM: i32 = 4;
        const LEFT: i32 = 1;
        const RIGHT: i32 = 2;
        let am = &self.ui.am;
        let (m_x, m_y) = (am.m_x, am.m_y);
        let (m_x2, m_y2) = (am.m_x.wrapping_add(am.m_w), am.m_y.wrapping_add(am.m_h));
        let mut o1 = 0;
        let mut o2 = 0;
        if a.1 > m_y2 { o1 = TOP; } else if a.1 < m_y { o1 = BOTTOM; }
        if b.1 > m_y2 { o2 = TOP; } else if b.1 < m_y { o2 = BOTTOM; }
        if o1 & o2 != 0 { return; }
        if a.0 < m_x { o1 |= LEFT; } else if a.0 > m_x2 { o1 |= RIGHT; }
        if b.0 < m_x { o2 |= LEFT; } else if b.0 > m_x2 { o2 |= RIGHT; }
        if o1 & o2 != 0 { return; }
        let mut fa = (self.cxmtof(a.0), self.cymtof(a.1));
        let mut fb = (self.cxmtof(b.0), self.cymtof(b.1));
        let oc = |p: (i32, i32)| {
            let mut c = 0;
            if p.1 < 0 { c |= TOP; } else if p.1 >= F_H { c |= BOTTOM; }
            if p.0 < 0 { c |= LEFT; } else if p.0 >= F_W { c |= RIGHT; }
            c
        };
        o1 = oc(fa);
        o2 = oc(fb);
        if o1 & o2 != 0 { return; }
        while o1 | o2 != 0 {
            let outside = if o1 != 0 { o1 } else { o2 };
            let tmp;
            if outside & TOP != 0 {
                let dy = fa.1 - fb.1;
                let dx = fb.0 - fa.0;
                tmp = (fa.0 + (dx.wrapping_mul(fa.1)) / dy, 0);
            } else if outside & BOTTOM != 0 {
                let dy = fa.1 - fb.1;
                let dx = fb.0 - fa.0;
                tmp = (fa.0 + (dx.wrapping_mul(fa.1 - F_H)) / dy, F_H - 1);
            } else if outside & RIGHT != 0 {
                let dy = fb.1 - fa.1;
                let dx = fb.0 - fa.0;
                tmp = (F_W - 1, fa.1 + (dy.wrapping_mul(F_W - 1 - fa.0)) / dx);
            } else {
                let dy = fb.1 - fa.1;
                let dx = fb.0 - fa.0;
                tmp = (0, fa.1 + (dy.wrapping_mul(-fa.0)) / dx);
            }
            if outside == o1 { fa = tmp; o1 = oc(fa); } else { fb = tmp; o2 = oc(fb); }
            if o1 & o2 != 0 { return; }
        }
        self.am_draw_fline(fa, fb, color);
    }

    fn am_draw_char(&mut self, shape: &[(i32, i32, i32, i32)], angle: Angle, color: u8, x: Fixed, y: Fixed) {
        let rot = |px: i32, py: i32| -> (i32, i32) {
            if angle == 0 { return (px, py); }
            let f = fine(angle);
            let (c, s) = (finecosine(f), finesine(f));
            (fixed_mul(px, c).wrapping_sub(fixed_mul(py, s)), fixed_mul(px, s).wrapping_add(fixed_mul(py, c)))
        };
        for &(ax, ay, bx, by) in shape {
            let a = rot(ax, ay);
            let b = rot(bx, by);
            self.am_draw_mline((a.0.wrapping_add(x), a.1.wrapping_add(y)), (b.0.wrapping_add(x), b.1.wrapping_add(y)), color);
        }
    }

    pub fn am_drawer(&mut self) {
        for p in self.r.screen[..(F_W * F_H) as usize].iter_mut() { *p = 0; }
        if self.ui.am.grid {
            let blk = 128 << FRACBITS;
            let am = self.ui.am.clone();
            let mut start = am.m_x;
            let r = start.wrapping_sub(self.bmaporgx) % blk;
            if r != 0 { start = start.wrapping_add(blk - r); }
            let end = am.m_x.wrapping_add(am.m_w);
            let mut x = start;
            while x < end {
                self.am_draw_mline((x, am.m_y), (x, am.m_y.wrapping_add(am.m_h)), 104);
                x = x.wrapping_add(blk);
            }
            let mut start = am.m_y;
            let r = start.wrapping_sub(self.bmaporgy) % blk;
            if r != 0 { start = start.wrapping_add(blk - r); }
            let end = am.m_y.wrapping_add(am.m_h);
            let mut y = start;
            while y < end {
                self.am_draw_mline((am.m_x, y), (am.m_x.wrapping_add(am.m_w), y), 104);
                y = y.wrapping_add(blk);
            }
        }
        let cheating = self.ui.am.cheating;
        let pl = self.am_player();
        let allmap = self.players[pl].powers[PW_ALLMAP] != 0;
        for i in 0..self.lines.len() {
            let l = &self.lines[i];
            let mapped = self.r.mapped_lines.get(i).copied().unwrap_or(false) || l.flags & 256 != 0;
            let color: Option<u8> = if cheating == 0 && l.flags & ML_DONTDRAW != 0 { None }
                else if cheating == 0 && !mapped { if allmap { Some(99) } else { None } }
                else if l.backsector.is_none() { Some(176) }
                else if l.special == 39 { Some(184) }
                else if l.flags & ML_SECRET != 0 { Some(176) }
                else {
                    let f = &self.sectors[l.frontsector];
                    let b = &self.sectors[l.backsector.unwrap()];
                    if f.floorheight != b.floorheight { Some(64) }
                    else if f.ceilingheight != b.ceilingheight { Some(231) }
                    else if cheating != 0 { Some(96) } else { None }
                };
            if let Some(c) = color {
                let (a, b) = ((l.v1.x, l.v1.y), (l.v2.x, l.v2.y));
                self.am_draw_mline(a, b, c);
            }
        }
        // players
        if !self.opts.netgame {
            let (x, y, a) = self.am_plr_pos();
            if cheating != 0 { self.am_draw_char(&CHEAT_ARROW, a, 209, x, y); } else { self.am_draw_char(&PLAYER_ARROW, a, 209, x, y); }
        } else {
            const COLORS: [u8; 4] = [112, 96, 64, 176];
            for i in 0..MAXPLAYERS {
                if self.opts.deathmatch != 0 && !self.opts.singledemo && i != pl { continue; }
                if !self.playeringame[i] { continue; }
                let mo = match self.players[i].mo { Some(m) => m, None => continue };
                let c = if self.players[i].powers[PW_INVISIBILITY] != 0 { 246 } else { COLORS[i] };
                let (x, y, a) = (self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[mo].angle);
                self.am_draw_char(&PLAYER_ARROW, a, c, x, y);
            }
        }
        if cheating == 2 {
            for s in 0..self.sectors.len() {
                let mut t = self.sectors[s].thinglist;
                while t != NIL {
                    let (x, y, a) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].angle);
                    self.am_draw_char(&THING_TRIANGLE, a, 112, x, y);
                    t = self.mobjs[t].snext;
                }
            }
        }
        self.r.screen[84 * 320 + 160] = 96;
        for i in 0..10 {
            if let Some((mx, my)) = self.ui.am.marks[i] {
                let fx = self.cxmtof(mx);
                let fy = self.cymtof(my);
                if fx >= 0 && fx <= F_W - 5 && fy >= 0 && fy <= F_H - 6 {
                    self.draw_patch(fx, fy, &format!("AMMNUM{}", i));
                }
            }
        }
    }
}
