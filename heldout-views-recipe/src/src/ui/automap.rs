//! Automap (chapter 10 §3).
use super::*;
use crate::fixed::*;
use crate::game::flow::{key, Event};

const FW: i32 = 320;
const FH: i32 = 168;

pub struct AmState {
    pub scale_mtof: Fixed,
    pub scale_ftom: Fixed,
    pub m_x: Fixed,
    pub m_y: Fixed,
    pub m_w: Fixed,
    pub m_h: Fixed,
    min_x: Fixed,
    min_y: Fixed,
    max_x: Fixed,
    max_y: Fixed,
    min_scale: Fixed,
    max_scale: Fixed,
    old: (Fixed, Fixed, Fixed, Fixed),
    pub followplayer: bool,
    pub grid: bool,
    pub cheating: i32,
    pub bigstate: bool,
    pub marks: [(Fixed, Fixed); 10],
    pub markpointnum: usize,
    lastlevel: i32,
    lastepisode: i32,
    oldloc: (Fixed, Fixed),
    paninc: (Fixed, Fixed),
    mtof_zoommul: Fixed,
    ftom_zoommul: Fixed,
    pub cheat: crate::game::cheat::CheatSeq,
    pub feed_pending: bool,
}

impl Default for AmState {
    fn default() -> Self {
        AmState {
            scale_mtof: 0,
            scale_ftom: 0,
            m_x: 0,
            m_y: 0,
            m_w: 0,
            m_h: 0,
            min_x: 0,
            min_y: 0,
            max_x: 0,
            max_y: 0,
            min_scale: 0,
            max_scale: 0,
            old: (0, 0, 0, 0),
            followplayer: true,
            grid: false,
            cheating: 0,
            bigstate: false,
            marks: [(-1, 0); 10],
            markpointnum: 0,
            lastlevel: -1,
            lastepisode: -1,
            oldloc: (MAXINT, 0),
            paninc: (0, 0),
            mtof_zoommul: FRACUNIT,
            ftom_zoommul: FRACUNIT,
            cheat: crate::game::cheat::CheatSeq::new(b"iddt", 0),
            feed_pending: false,
        }
    }
}

impl AmState {
    fn ftom(&self, x: i32) -> Fixed {
        fixed_mul(x << 16, self.scale_ftom)
    }
    fn mtof(&self, x: Fixed) -> i32 {
        fixed_mul(x, self.scale_mtof) >> 16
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
    }
    fn set_scale(&mut self, s: Fixed) {
        self.scale_mtof = s;
        self.scale_ftom = fixed_div(FRACUNIT, s);
    }
    fn change_window_loc(&mut self) {
        if self.paninc != (0, 0) {
            self.followplayer = false;
            self.oldloc.0 = MAXINT;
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
    }
}

const ARROW: [(i32, i32, i32, i32); 7] = [
    (-1048576, 0, 1198372, 0),
    (1198372, 0, 599186, 299593),
    (1198372, 0, 599186, -299593),
    (-1048576, 0, -1348168, 299593),
    (-1048576, 0, -1348168, -299593),
    (-748983, 0, -1048576, 299593),
    (-748983, 0, -1048576, -299593),
];
const CHEAT_ARROW: [(i32, i32, i32, i32); 16] = [
    (-1048576, 0, 1198372, 0),
    (1198372, 0, 599186, 199728),
    (1198372, 0, 599186, -199728),
    (-1048576, 0, -1348168, 199728),
    (-1048576, 0, -1348168, -199728),
    (-748983, 0, -1048576, 199728),
    (-748983, 0, -1048576, -199728),
    (-599186, 0, -599186, -199728),
    (-599186, -199728, -399458, -199728),
    (-399458, -199728, -399458, 299593),
    (-199728, 0, -199728, -199728),
    (-199728, -199728, 0, -199728),
    (0, -199728, 0, 299593),
    (199728, 299593, 199728, -171196),
    (199728, -171196, 237177, -208645),
    (237177, -208645, 319565, -171196),
];
const TRIANGLE: [(i32, i32, i32, i32); 3] =
    [(-524288, -734000, 1048576, 0), (1048576, 0, -524288, 734000), (-524288, 734000, -524288, -734000)];

impl Game {
    fn am_player(&self) -> usize {
        if self.playeringame[self.consoleplayer] {
            self.consoleplayer
        } else {
            (0..4).find(|&i| self.playeringame[i]).unwrap_or(0)
        }
    }

    fn am_player_pos(&self) -> (Fixed, Fixed, Angle) {
        match self.players[self.am_player()].mo {
            Some(m) => {
                let m = &self.mobjs[m as usize];
                (m.x, m.y, m.angle)
            }
            None => (0, 0, 0),
        }
    }

    fn am_level_init(&mut self) {
        let a = &mut self.ui.am;
        a.marks = [(-1, 0); 10];
        a.markpointnum = 0;
        let (mut minx, mut miny, mut maxx, mut maxy) = (MAXINT, MAXINT, -MAXINT, -MAXINT);
        for v in &self.vertexes {
            if v.x < minx {
                minx = v.x;
            } else if v.x > maxx {
                maxx = v.x;
            }
            if v.y < miny {
                miny = v.y;
            } else if v.y > maxy {
                maxy = v.y;
            }
        }
        a.min_x = minx;
        a.min_y = miny;
        a.max_x = maxx;
        a.max_y = maxy;
        let mw = maxx.wrapping_sub(minx);
        let mh = maxy.wrapping_sub(miny);
        let sa = fixed_div(FW << 16, mw);
        let sb = fixed_div(FH << 16, mh);
        a.min_scale = sa.min(sb);
        a.max_scale = 344064;
        let mut s = fixed_div(a.min_scale, 45875);
        if s > a.max_scale {
            s = a.min_scale;
        }
        a.set_scale(s);
    }

    /// AM_Start
    pub fn am_start(&mut self) {
        if self.ui.am.lastlevel != self.map || self.ui.am.lastepisode != self.episode {
            self.am_level_init();
            self.ui.am.lastlevel = self.map;
            self.ui.am.lastepisode = self.episode;
        }
        self.ui.automapactive = true;
        let (px, py, _) = self.am_player_pos();
        let a = &mut self.ui.am;
        a.oldloc.0 = MAXINT;
        a.paninc = (0, 0);
        a.ftom_zoommul = FRACUNIT;
        a.mtof_zoommul = FRACUNIT;
        a.m_w = a.ftom(FW);
        a.m_h = a.ftom(FH);
        a.m_x = px.wrapping_sub(a.m_w / 2);
        a.m_y = py.wrapping_sub(a.m_h / 2);
        a.change_window_loc();
        a.old = (a.m_x, a.m_y, a.m_w, a.m_h);
        self.ui.st.firsttime = true;
        if self.ui.am.feed_pending {
            self.ui.am.feed_pending = false;
            self.cheat_feed(0);
        }
    }

    /// closing by death or level end (feeds the cheats)
    pub fn am_stop(&mut self) {
        if self.ui.automapactive {
            self.ui.automapactive = false;
            self.cheat_feed(0);
        }
    }

    /// closing by a new or loaded game
    pub fn am_stop_newgame(&mut self) {
        if self.ui.automapactive {
            self.ui.automapactive = false;
            self.ui.am.feed_pending = true;
        }
    }

    pub fn am_responder(&mut self, ev: Event) -> bool {
        if !self.ui.automapactive {
            if let Event::KeyDown(key::TAB) = ev {
                self.am_start();
                self.ui.viewactive = false;
                return true;
            }
            return false;
        }
        match ev {
            Event::KeyDown(k) => {
                let mut rc = true;
                let cp = self.consoleplayer;
                let follow = self.ui.am.followplayer;
                let pan = self.ui.am.ftom(4);
                match k {
                    key::RIGHT if !follow => self.ui.am.paninc.0 = pan,
                    key::LEFT if !follow => self.ui.am.paninc.0 = -pan,
                    key::UP if !follow => self.ui.am.paninc.1 = pan,
                    key::DOWN if !follow => self.ui.am.paninc.1 = -pan,
                    key::RIGHT | key::LEFT | key::UP | key::DOWN => rc = false,
                    key::MINUS => {
                        self.ui.am.mtof_zoommul = 64250;
                        self.ui.am.ftom_zoommul = 66846;
                    }
                    key::EQUALS => {
                        self.ui.am.mtof_zoommul = 66846;
                        self.ui.am.ftom_zoommul = 64250;
                    }
                    key::TAB => {
                        self.ui.am.bigstate = false;
                        self.ui.viewactive = true;
                        self.am_stop();
                    }
                    _ => {
                        let c = key::to_char(k);
                        match c {
                            b'0' => {
                                let a = &mut self.ui.am;
                                a.bigstate = !a.bigstate;
                                if a.bigstate {
                                    a.old = (a.m_x, a.m_y, a.m_w, a.m_h);
                                    let s = a.min_scale;
                                    a.set_scale(s);
                                    a.activate_new_scale();
                                } else {
                                    let (px, py, _) = self.am_player_pos();
                                    let a = &mut self.ui.am;
                                    a.m_w = a.old.2;
                                    a.m_h = a.old.3;
                                    if !a.followplayer {
                                        a.m_x = a.old.0;
                                        a.m_y = a.old.1;
                                    } else {
                                        a.m_x = px.wrapping_sub(a.m_w / 2);
                                        a.m_y = py.wrapping_sub(a.m_h / 2);
                                    }
                                    let s = fixed_div(FW << 16, a.m_w);
                                    a.set_scale(s);
                                }
                            }
                            b'f' => {
                                let a = &mut self.ui.am;
                                a.followplayer = !a.followplayer;
                                a.oldloc.0 = MAXINT;
                                let t = if a.followplayer { "follow mode on" } else { "follow mode off" };
                                self.players[cp].message = Some(self.text(t));
                            }
                            b'g' => {
                                self.ui.am.grid = !self.ui.am.grid;
                                let t = if self.ui.am.grid { "grid on" } else { "grid off" };
                                self.players[cp].message = Some(self.text(t));
                            }
                            b'm' => {
                                let n = self.ui.am.markpointnum;
                                self.players[cp].message = Some(format!("{} {}", self.text("marked spot"), n));
                                let a = &mut self.ui.am;
                                a.marks[n] = (a.m_x + a.m_w / 2, a.m_y + a.m_h / 2);
                                a.markpointnum = (n + 1) % 10;
                            }
                            b'c' => {
                                self.ui.am.marks = [(-1, 0); 10];
                                self.ui.am.markpointnum = 0;
                                self.players[cp].message = Some(self.text("marks cleared"));
                            }
                            _ => rc = false,
                        }
                    }
                }
                if self.deathmatch == 0 && self.ui.am.cheat.check(key::to_char(k)) {
                    rc = false;
                    self.ui.am.cheating = (self.ui.am.cheating + 1) % 3;
                }
                rc
            }
            Event::KeyUp(k) => {
                let follow = self.ui.am.followplayer;
                match k {
                    key::RIGHT | key::LEFT if !follow => self.ui.am.paninc.0 = 0,
                    key::UP | key::DOWN if !follow => self.ui.am.paninc.1 = 0,
                    key::MINUS | key::EQUALS => {
                        self.ui.am.mtof_zoommul = FRACUNIT;
                        self.ui.am.ftom_zoommul = FRACUNIT;
                    }
                    _ => {}
                }
                false
            }
            _ => false,
        }
    }

    pub fn am_ticker(&mut self) {
        if !self.ui.automapactive {
            return;
        }
        if self.ui.am.followplayer {
            let (px, py, _) = self.am_player_pos();
            let a = &mut self.ui.am;
            if a.oldloc != (px, py) {
                a.m_x = a.ftom(a.mtof(px)).wrapping_sub(a.m_w / 2);
                a.m_y = a.ftom(a.mtof(py)).wrapping_sub(a.m_h / 2);
                a.oldloc = (px, py);
            }
        }
        let a = &mut self.ui.am;
        if a.ftom_zoommul != FRACUNIT {
            let s = fixed_mul(a.scale_mtof, a.mtof_zoommul);
            a.set_scale(s);
            if a.scale_mtof < a.min_scale {
                let s = a.min_scale;
                a.set_scale(s);
            } else if a.scale_mtof > a.max_scale {
                let s = a.max_scale;
                a.set_scale(s);
            }
            a.activate_new_scale();
        }
        if a.paninc != (0, 0) {
            a.change_window_loc();
        }
    }

    fn am_mline(&self, scr: &mut Scr, ax: Fixed, ay: Fixed, bx: Fixed, by: Fixed, color: u8) {
        let a = &self.ui.am;
        let (mx2, my2) = (a.m_x.wrapping_add(a.m_w), a.m_y.wrapping_add(a.m_h));
        const TOP: i32 = 8;
        const BOTTOM: i32 = 4;
        const LEFT: i32 = 1;
        const RIGHT: i32 = 2;
        let mut o1 = 0;
        let mut o2 = 0;
        if ay > my2 {
            o1 = TOP;
        } else if ay < a.m_y {
            o1 = BOTTOM;
        }
        if by > my2 {
            o2 = TOP;
        } else if by < a.m_y {
            o2 = BOTTOM;
        }
        if o1 & o2 != 0 {
            return;
        }
        if ax < a.m_x {
            o1 |= LEFT;
        } else if ax > mx2 {
            o1 |= RIGHT;
        }
        if bx < a.m_x {
            o2 |= LEFT;
        } else if bx > mx2 {
            o2 |= RIGHT;
        }
        if o1 & o2 != 0 {
            return;
        }
        let mut p1 = (a.cx(ax), a.cy(ay));
        let mut p2 = (a.cx(bx), a.cy(by));
        let oc = |p: (i32, i32)| -> i32 {
            let mut o = 0;
            if p.1 < 0 {
                o |= TOP;
            } else if p.1 >= FH {
                o |= BOTTOM;
            }
            if p.0 < 0 {
                o |= LEFT;
            } else if p.0 >= FW {
                o |= RIGHT;
            }
            o
        };
        o1 = oc(p1);
        o2 = oc(p2);
        if o1 & o2 != 0 {
            return;
        }
        while o1 | o2 != 0 {
            let outside = if o1 != 0 { o1 } else { o2 };
            let tmp;
            if outside & TOP != 0 {
                let dy = p1.1 - p2.1;
                let dx = p2.0 - p1.0;
                tmp = (p1.0 + (dx * p1.1) / dy, 0);
            } else if outside & BOTTOM != 0 {
                let dy = p1.1 - p2.1;
                let dx = p2.0 - p1.0;
                tmp = (p1.0 + (dx * (p1.1 - FH)) / dy, FH - 1);
            } else if outside & RIGHT != 0 {
                let dy = p2.1 - p1.1;
                let dx = p2.0 - p1.0;
                tmp = (FW - 1, p1.1 + (dy * (FW - 1 - p1.0)) / dx);
            } else {
                let dy = p2.1 - p1.1;
                let dx = p2.0 - p1.0;
                tmp = (0, p1.1 + (dy * (-p1.0)) / dx);
            }
            if outside == o1 {
                p1 = tmp;
                o1 = oc(p1);
            } else {
                p2 = tmp;
                o2 = oc(p2);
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
                scr.put(x as usize, y as usize, color);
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

    fn am_shape(&self, scr: &mut Scr, shape: &[(i32, i32, i32, i32)], angle: Angle, x: Fixed, y: Fixed, color: u8) {
        let rot = |px: i32, py: i32| -> (i32, i32) {
            if angle == 0 {
                return (px, py);
            }
            let (c, s) = (cos_a(angle), sin_a(angle));
            (fixed_mul(px, c).wrapping_sub(fixed_mul(py, s)), fixed_mul(px, s).wrapping_add(fixed_mul(py, c)))
        };
        for &(ax, ay, bx, by) in shape {
            let a = rot(ax, ay);
            let b = rot(bx, by);
            self.am_mline(scr, a.0.wrapping_add(x), a.1.wrapping_add(y), b.0.wrapping_add(x), b.1.wrapping_add(y), color);
        }
    }

    /// AM_Drawer
    pub fn am_drawer(&mut self, scr: &mut Scr) {
        if !self.ui.automapactive {
            return;
        }
        for i in 0..(320 * 168) {
            scr.put(i % 320, i / 320, 0);
        }
        let a = &self.ui.am;
        if a.grid {
            let unit = 128 << 16;
            let mut start = a.m_x;
            let r = (start.wrapping_sub(self.bmaporgx)) % unit;
            if r != 0 {
                start = start.wrapping_add(unit - r);
            }
            let end = a.m_x.wrapping_add(a.m_w);
            let mut x = start;
            while x < end {
                self.am_mline(scr, x, a.m_y, x, a.m_y.wrapping_add(a.m_h), 104);
                x = x.wrapping_add(unit);
            }
            let mut start = a.m_y;
            let r = (start.wrapping_sub(self.bmaporgy)) % unit;
            if r != 0 {
                start = start.wrapping_add(unit - r);
            }
            let end = a.m_y.wrapping_add(a.m_h);
            let mut y = start;
            while y < end {
                self.am_mline(scr, a.m_x, y, a.m_x.wrapping_add(a.m_w), y, 104);
                y = y.wrapping_add(unit);
            }
        }
        let cheating = a.cheating;
        let allmap = self.players[self.am_player()].powers[PW_ALLMAP] != 0;
        for l in &self.lines {
            let v1 = self.vertexes[l.v1];
            let v2 = self.vertexes[l.v2];
            let color = if cheating == 0 && l.flags & ML_DONTDRAW != 0 {
                continue;
            } else if cheating == 0 && l.flags & ML_MAPPED == 0 {
                if allmap {
                    99
                } else {
                    continue;
                }
            } else if l.backsector.is_none() {
                176
            } else if l.special == 39 {
                184
            } else if l.flags & ML_SECRET != 0 {
                176
            } else if self.sectors[l.backsector.unwrap()].floorheight != self.sectors[l.frontsector].floorheight {
                64
            } else if self.sectors[l.backsector.unwrap()].ceilingheight != self.sectors[l.frontsector].ceilingheight {
                231
            } else if cheating != 0 {
                96
            } else {
                continue;
            };
            self.am_mline(scr, v1.x, v1.y, v2.x, v2.y, color);
        }
        // players
        if !self.netgame {
            let (x, y, ang) = self.am_player_pos();
            if cheating != 0 {
                self.am_shape(scr, &CHEAT_ARROW, ang, x, y, 209);
            } else {
                self.am_shape(scr, &ARROW, ang, x, y, 209);
            }
        } else {
            let me = self.am_player();
            for i in 0..4 {
                if self.deathmatch != 0 && !self.singledemo && i != me {
                    continue;
                }
                if !self.playeringame[i] {
                    continue;
                }
                let p = &self.players[i];
                if let Some(m) = p.mo {
                    let m = &self.mobjs[m as usize];
                    let color = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { [112, 96, 64, 176][i] };
                    self.am_shape(scr, &ARROW, m.angle, m.x, m.y, color);
                }
            }
        }
        if cheating == 2 {
            for s in 0..self.sectors.len() {
                let mut t = self.sectors[s].thinglist;
                while t != NIL {
                    let m = &self.mobjs[t as usize];
                    self.am_shape(scr, &TRIANGLE, m.angle, m.x, m.y, 112);
                    t = m.snext;
                }
            }
        }
        scr.put(160, 84, 96);
        for i in 0..10 {
            let (mx, my) = self.ui.am.marks[i];
            if mx != -1 {
                let fx = self.ui.am.cx(mx);
                let fy = self.ui.am.cy(my);
                if (0..=315).contains(&fx) && (0..=162).contains(&fy) {
                    let p = self.patch(&format!("ammnum{}", i));
                    scr.draw_patch(fx, fy, &p, false);
                }
            }
        }
    }
}
