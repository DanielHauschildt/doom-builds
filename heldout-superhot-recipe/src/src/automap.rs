// Automap (spec chapter 10 §3).
use crate::fixed::*;
use crate::game::*;
use crate::input::*;
use crate::level::*;

const FW: i32 = 320;
const FH: i32 = 168;
const ZOOMIN: i32 = 66846;
const ZOOMOUT: i32 = 64250;

pub struct AmState {
    pub stopped: bool,
    pub lastlevel: i32,
    pub lastepisode: i32,
    pub m_x: Fixed,
    pub m_y: Fixed,
    pub m_w: Fixed,
    pub m_h: Fixed,
    pub min_x: Fixed,
    pub min_y: Fixed,
    pub max_x: Fixed,
    pub max_y: Fixed,
    pub scale_mtof: Fixed,
    pub scale_ftom: Fixed,
    pub min_scale: Fixed,
    pub max_scale: Fixed,
    pub follow: bool,
    pub grid: bool,
    pub cheating: i32,
    pub bigstate: bool,
    pub old: (Fixed, Fixed, Fixed, Fixed),
    pub oldloc: (Fixed, Fixed),
    pub paninc: (Fixed, Fixed),
    pub mtof_zoommul: Fixed,
    pub ftom_zoommul: Fixed,
    pub marks: [(Fixed, Fixed); 10],
    pub markpointnum: usize,
    pub iddt_pos: usize,
}

impl Default for AmState {
    fn default() -> Self {
        AmState {
            stopped: true,
            lastlevel: -1,
            lastepisode: -1,
            m_x: 0,
            m_y: 0,
            m_w: 0,
            m_h: 0,
            min_x: 0,
            min_y: 0,
            max_x: 0,
            max_y: 0,
            scale_mtof: 0,
            scale_ftom: 0,
            min_scale: 0,
            max_scale: 0,
            follow: true,
            grid: false,
            cheating: 0,
            bigstate: false,
            old: (0, 0, 0, 0),
            oldloc: (MAXINT, 0),
            paninc: (0, 0),
            mtof_zoommul: FRACUNIT,
            ftom_zoommul: FRACUNIT,
            marks: [(-1, -1); 10],
            markpointnum: 0,
            iddt_pos: 0,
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
const TRIANGLE: [(i32, i32, i32, i32); 3] = [(-524288, -734000, 1048576, 0), (1048576, 0, -524288, 734000), (-524288, 734000, -524288, -734000)];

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
    fn min_out(&mut self) {
        self.scale_mtof = self.min_scale;
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }
    fn max_out(&mut self) {
        self.scale_mtof = self.max_scale;
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }
    fn change_window_loc(&mut self) {
        if self.paninc != (0, 0) {
            self.follow = false;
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

impl Game {
    fn am_player(&self) -> usize {
        if self.playeringame[self.consoleplayer] {
            self.consoleplayer
        } else {
            (0..4).find(|&i| self.playeringame[i]).unwrap_or(0)
        }
    }

    fn am_level_init(&mut self) {
        let am = &mut self.ui.am;
        am.marks = [(-1, -1); 10];
        am.markpointnum = 0;
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (MAXINT, MAXINT, -MAXINT, -MAXINT);
        for v in &self.level.vertexes {
            if v.x < min_x {
                min_x = v.x;
            } else if v.x > max_x {
                max_x = v.x;
            }
            if v.y < min_y {
                min_y = v.y;
            } else if v.y > max_y {
                max_y = v.y;
            }
        }
        am.min_x = min_x;
        am.min_y = min_y;
        am.max_x = max_x;
        am.max_y = max_y;
        let a = fixed_div(FW << 16, max_x.wrapping_sub(min_x));
        let b = fixed_div(FH << 16, max_y.wrapping_sub(min_y));
        am.min_scale = a.min(b);
        am.max_scale = fixed_div(FH << 16, 2 * 16 * FRACUNIT);
        am.scale_mtof = fixed_div(am.min_scale, 45875);
        if am.scale_mtof > am.max_scale {
            am.scale_mtof = am.min_scale;
        }
        am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
    }

    pub fn am_start(&mut self) {
        if !self.ui.am.stopped {
            self.am_stop();
        }
        self.ui.am.stopped = false;
        if self.ui.am.lastlevel != self.gamemap || self.ui.am.lastepisode != self.gameepisode {
            self.am_level_init();
            self.ui.am.lastlevel = self.gamemap;
            self.ui.am.lastepisode = self.gameepisode;
        }
        self.automapactive = true;
        let p = self.am_player();
        let (px, py) = match self.players[p].mo {
            Some(m) => (self.mobjs[m as usize].x, self.mobjs[m as usize].y),
            None => (0, 0),
        };
        let am = &mut self.ui.am;
        am.oldloc.0 = MAXINT;
        am.paninc = (0, 0);
        am.ftom_zoommul = FRACUNIT;
        am.mtof_zoommul = FRACUNIT;
        am.m_w = am.ftom(FW);
        am.m_h = am.ftom(FH);
        am.m_x = px - am.m_w / 2;
        am.m_y = py - am.m_h / 2;
        am.change_window_loc();
        am.old = (am.m_x, am.m_y, am.m_w, am.m_h);
        self.ui.st.firsttime = true;
    }

    /// Closes the map; feeds the cheats (spec 10 §3.2).
    pub fn am_stop(&mut self) {
        self.automapactive = false;
        self.ui.am.stopped = true;
        self.cheat_responder(0);
    }

    pub fn am_responder(&mut self, ev: Event) -> bool {
        if !self.automapactive {
            if let Event::KeyDown(KEY_TAB) = ev {
                self.am_start();
                self.viewactive = false;
                return true;
            }
            return false;
        }
        match ev {
            Event::KeyDown(k) => {
                let mut rc = true;
                let p = self.am_player();
                let am = &mut self.ui.am;
                let pan = am.ftom(4);
                match k {
                    KEY_RIGHTARROW if !am.follow => am.paninc.0 = pan,
                    KEY_LEFTARROW if !am.follow => am.paninc.0 = -pan,
                    KEY_UPARROW if !am.follow => am.paninc.1 = pan,
                    KEY_DOWNARROW if !am.follow => am.paninc.1 = -pan,
                    KEY_RIGHTARROW | KEY_LEFTARROW | KEY_UPARROW | KEY_DOWNARROW => rc = false,
                    b'-' => {
                        am.mtof_zoommul = ZOOMOUT;
                        am.ftom_zoommul = ZOOMIN;
                    }
                    b'=' => {
                        am.mtof_zoommul = ZOOMIN;
                        am.ftom_zoommul = ZOOMOUT;
                    }
                    KEY_TAB => {
                        am.bigstate = false;
                        self.viewactive = true;
                        self.am_stop();
                    }
                    b'0' => {
                        am.bigstate = !am.bigstate;
                        if am.bigstate {
                            am.old = (am.m_x, am.m_y, am.m_w, am.m_h);
                            am.min_out();
                        } else {
                            am.m_w = am.old.2;
                            am.m_h = am.old.3;
                            if !am.follow {
                                am.m_x = am.old.0;
                                am.m_y = am.old.1;
                            } else if let Some(m) = self.players[p].mo {
                                let mo = &self.mobjs[m as usize];
                                am.m_x = mo.x - am.m_w / 2;
                                am.m_y = mo.y - am.m_h / 2;
                            }
                            am.scale_mtof = fixed_div(FW << 16, am.m_w);
                            am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
                        }
                    }
                    b'f' => {
                        am.follow = !am.follow;
                        am.oldloc.0 = MAXINT;
                        let t = if am.follow { "follow mode on" } else { "follow mode off" };
                        let t = self.text_by_key(t);
                        self.players[self.consoleplayer].message = Some(t);
                    }
                    b'g' => {
                        am.grid = !am.grid;
                        let t = if am.grid { "grid on" } else { "grid off" };
                        let t = self.text_by_key(t);
                        self.players[self.consoleplayer].message = Some(t);
                    }
                    b'm' => {
                        let n = am.markpointnum;
                        am.marks[n] = (am.m_x + am.m_w / 2, am.m_y + am.m_h / 2);
                        am.markpointnum = (n + 1) % 10;
                        let t = format!("{} {}", self.text_by_key("marked spot"), n);
                        self.players[self.consoleplayer].message = Some(t);
                    }
                    b'c' => {
                        am.marks = [(-1, -1); 10];
                        am.markpointnum = 0;
                        let t = self.text_by_key("marks cleared");
                        self.players[self.consoleplayer].message = Some(t);
                    }
                    _ => rc = false,
                }
                if self.deathmatch == 0 {
                    let seq: Vec<u8> = {
                        let c = self.cheats.list.iter().find(|c| c.name == "Map cheat");
                        c.map(|c| c.seq.clone()).unwrap_or_else(|| b"iddt".to_vec())
                    };
                    let am = &mut self.ui.am;
                    if !seq.is_empty() && am.iddt_pos < seq.len() && k.to_ascii_lowercase() == seq[am.iddt_pos] {
                        am.iddt_pos += 1;
                        if am.iddt_pos == seq.len() {
                            am.iddt_pos = 0;
                            rc = false;
                            am.cheating = (am.cheating + 1) % 3;
                        }
                    } else {
                        am.iddt_pos = 0;
                    }
                }
                rc
            }
            Event::KeyUp(k) => {
                let am = &mut self.ui.am;
                match k {
                    KEY_RIGHTARROW | KEY_LEFTARROW => {
                        if !am.follow {
                            am.paninc.0 = 0;
                        }
                    }
                    KEY_UPARROW | KEY_DOWNARROW => {
                        if !am.follow {
                            am.paninc.1 = 0;
                        }
                    }
                    b'-' | b'=' => {
                        am.mtof_zoommul = FRACUNIT;
                        am.ftom_zoommul = FRACUNIT;
                    }
                    _ => {}
                }
                false
            }
            _ => false,
        }
    }

    pub fn am_ticker(&mut self) {
        if !self.automapactive {
            return;
        }
        let p = self.am_player();
        let pos = self.players[p].mo.map(|m| (self.mobjs[m as usize].x, self.mobjs[m as usize].y));
        let am = &mut self.ui.am;
        if am.follow {
            if let Some((x, y)) = pos {
                if am.oldloc != (x, y) {
                    am.m_x = am.ftom(am.mtof(x)) - am.m_w / 2;
                    am.m_y = am.ftom(am.mtof(y)) - am.m_h / 2;
                    am.oldloc = (x, y);
                }
            }
        }
        if am.ftom_zoommul != FRACUNIT {
            am.scale_mtof = fixed_mul(am.scale_mtof, am.mtof_zoommul);
            am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
            if am.scale_mtof < am.min_scale {
                am.min_out();
            } else if am.scale_mtof > am.max_scale {
                am.max_out();
            } else {
                am.activate_new_scale();
            }
        }
        if am.paninc != (0, 0) {
            am.change_window_loc();
        }
    }

    fn am_line(&mut self, ax: Fixed, ay: Fixed, bx: Fixed, by: Fixed, color: u8) {
        let am = &self.ui.am;
        let (m_x2, m_y2) = (am.m_x + am.m_w, am.m_y + am.m_h);
        let oc = |x: Fixed, y: Fixed| -> i32 {
            let mut o = 0;
            if y > m_y2 {
                o |= 1;
            } else if y < am.m_y {
                o |= 2;
            }
            if x > m_x2 {
                o |= 4;
            } else if x < am.m_x {
                o |= 8;
            }
            o
        };
        if oc(ax, ay) & oc(bx, by) != 0 {
            return;
        }
        let (mut a, mut b) = ((am.cx(ax), am.cy(ay)), (am.cx(bx), am.cy(by)));
        let doc = |x: i32, y: i32| -> i32 {
            let mut o = 0;
            if y < 0 {
                o |= 1;
            } else if y >= FH {
                o |= 2;
            }
            if x < 0 {
                o |= 8;
            } else if x >= FW {
                o |= 4;
            }
            o
        };
        let mut o1 = doc(a.0, a.1);
        let mut o2 = doc(b.0, b.1);
        if o1 & o2 != 0 {
            return;
        }
        while o1 | o2 != 0 {
            let outside = if o1 != 0 { o1 } else { o2 };
            let tmp;
            if outside & 1 != 0 {
                let dy = a.1 - b.1;
                let dx = b.0 - a.0;
                tmp = (a.0 + (dx * a.1) / dy, 0);
            } else if outside & 2 != 0 {
                let dy = a.1 - b.1;
                let dx = b.0 - a.0;
                tmp = (a.0 + (dx * (a.1 - FH)) / dy, FH - 1);
            } else if outside & 4 != 0 {
                let dy = b.1 - a.1;
                let dx = b.0 - a.0;
                tmp = (FW - 1, a.1 + (dy * (FW - 1 - a.0)) / dx);
            } else {
                let dy = b.1 - a.1;
                let dx = b.0 - a.0;
                tmp = (0, a.1 + (dy * (-a.0)) / dx);
            }
            if outside == o1 {
                a = tmp;
                o1 = doc(a.0, a.1);
            } else {
                b = tmp;
                o2 = doc(b.0, b.1);
            }
            if o1 & o2 != 0 {
                return;
            }
        }
        // draw
        let dx = b.0 - a.0;
        let ax2 = 2 * dx.abs();
        let sx = if dx < 0 { -1 } else { 1 };
        let dy = b.1 - a.1;
        let ay2 = 2 * dy.abs();
        let sy = if dy < 0 { -1 } else { 1 };
        let (mut x, mut y) = a;
        let scr = &mut self.video.screen;
        let mut put = |x: i32, y: i32| {
            if (0..FW).contains(&x) && (0..FH).contains(&y) {
                scr[(y * 320 + x) as usize] = color;
            }
        };
        if ax2 > ay2 {
            let mut d = ay2 - ax2 / 2;
            loop {
                put(x, y);
                if x == b.0 {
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
                if y == b.1 {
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

    fn am_shape(&mut self, shape: &[(i32, i32, i32, i32)], angle: Angle, color: u8, x: Fixed, y: Fixed) {
        for &(ax, ay, bx, by) in shape {
            let rot = |px: i32, py: i32| -> (i32, i32) {
                if angle == 0 {
                    return (px, py);
                }
                let i = (angle >> ANGLETOFINESHIFT) as usize;
                let (c, s) = (finecosine(i), finesine(i));
                (fixed_mul(px, c) - fixed_mul(py, s), fixed_mul(px, s) + fixed_mul(py, c))
            };
            let (ax, ay) = rot(ax, ay);
            let (bx, by) = rot(bx, by);
            self.am_line(ax + x, ay + y, bx + x, by + y, color);
        }
    }

    pub fn am_drawer(&mut self) {
        if !self.automapactive {
            return;
        }
        for p in self.video.screen[..320 * 168].iter_mut() {
            *p = 0;
        }
        let am = &self.ui.am;
        if am.grid {
            let (m_x, m_y, m_w, m_h) = (am.m_x, am.m_y, am.m_w, am.m_h);
            let b = 128 << 16;
            let mut start = m_x;
            let r = (start - self.level.bmaporgx) % b;
            if r != 0 {
                start += b - r;
            }
            let mut x = start;
            while x < m_x + m_w {
                self.am_line(x, m_y, x, m_y + m_h, 104);
                x += b;
            }
            let mut start = m_y;
            let r = (start - self.level.bmaporgy) % b;
            if r != 0 {
                start += b - r;
            }
            let mut y = start;
            while y < m_y + m_h {
                self.am_line(m_x, y, m_x + m_w, y, 104);
                y += b;
            }
        }
        let cheating = self.ui.am.cheating;
        let p = self.am_player();
        let allmap = self.players[p].powers[crate::defs::PW_ALLMAP] != 0;
        for i in 0..self.level.lines.len() {
            let l = &self.level.lines[i];
            let (v1, v2) = (self.level.vertexes[l.v1], self.level.vertexes[l.v2]);
            let color = if cheating != 0 || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && cheating == 0 {
                    continue;
                }
                match l.backsector {
                    None => 176,
                    Some(bs) => {
                        let fs = &self.level.sectors[l.frontsector];
                        let bs = &self.level.sectors[bs];
                        if l.special == 39 {
                            184
                        } else if l.flags & ML_SECRET != 0 {
                            176
                        } else if bs.floorheight != fs.floorheight {
                            64
                        } else if bs.ceilingheight != fs.ceilingheight {
                            231
                        } else if cheating != 0 {
                            96
                        } else {
                            continue;
                        }
                    }
                }
            } else if allmap {
                if l.flags & ML_DONTDRAW != 0 {
                    continue;
                }
                99
            } else {
                continue;
            };
            self.am_line(v1.x, v1.y, v2.x, v2.y, color);
        }
        // players
        if !self.netgame {
            if let Some(m) = self.players[p].mo {
                let mo = &self.mobjs[m as usize];
                let (a, x, y) = (mo.angle, mo.x, mo.y);
                if cheating != 0 {
                    self.am_shape(&CHEAT_ARROW, a, 209, x, y);
                } else {
                    self.am_shape(&ARROW, a, 209, x, y);
                }
            }
        } else {
            const COLORS: [u8; 4] = [112, 96, 64, 176];
            for i in 0..4 {
                if self.deathmatch != 0 && !self.singledemo && i != p {
                    continue;
                }
                if !self.playeringame[i] {
                    continue;
                }
                let color = if self.players[i].powers[crate::defs::PW_INVISIBILITY] != 0 { 246 } else { COLORS[i] };
                if let Some(m) = self.players[i].mo {
                    let mo = &self.mobjs[m as usize];
                    let (a, x, y) = (mo.angle, mo.x, mo.y);
                    self.am_shape(&ARROW, a, color, x, y);
                }
            }
        }
        if cheating == 2 {
            for s in 0..self.level.numsectors {
                let mut t = self.level.sectors[s].thinglist;
                while let Some(id) = t {
                    let mo = &self.mobjs[id as usize];
                    let (a, x, y, n) = (mo.angle, mo.x, mo.y, mo.snext);
                    self.am_shape(&TRIANGLE, a, 112, x, y);
                    t = n;
                }
            }
        }
        self.video.screen[84 * 320 + 160] = 96;
        for i in 0..10 {
            let (mx, my) = self.ui.am.marks[i];
            if mx != -1 {
                let fx = self.ui.am.cx(mx);
                let fy = self.ui.am.cy(my);
                if fx >= 0 && fx <= FW - 5 && fy >= 0 && fy <= FH - 6 {
                    self.video.draw_patch(&self.wad, fx, fy, &format!("AMMNUM{}", i));
                }
            }
        }
    }
}
