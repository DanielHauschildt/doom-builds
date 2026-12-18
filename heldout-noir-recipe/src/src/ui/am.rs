// Automap (chapter 10 §3).
use crate::defs::*;
use crate::game::Game;
use crate::input::*;
use crate::math::*;

const F_W: i32 = 320;
const F_H: i32 = 168;
const ZOOM_IN: i32 = 66846;
const ZOOM_OUT: i32 = 64250;
const PLAYERRADIUS: i32 = 16 * FRACUNIT;

type MLine = ((i32, i32), (i32, i32));

const PLAYER_ARROW: [MLine; 7] = [
    ((-1048576, 0), (1198372, 0)),
    ((1198372, 0), (599186, 299593)),
    ((1198372, 0), (599186, -299593)),
    ((-1048576, 0), (-1348168, 299593)),
    ((-1048576, 0), (-1348168, -299593)),
    ((-748983, 0), (-1048576, 299593)),
    ((-748983, 0), (-1048576, -299593)),
];
const CHEAT_ARROW: [MLine; 16] = [
    ((-1048576, 0), (1198372, 0)),
    ((1198372, 0), (599186, 199728)),
    ((1198372, 0), (599186, -199728)),
    ((-1048576, 0), (-1348168, 199728)),
    ((-1048576, 0), (-1348168, -199728)),
    ((-748983, 0), (-1048576, 199728)),
    ((-748983, 0), (-1048576, -199728)),
    ((-599186, 0), (-599186, -199728)),
    ((-599186, -199728), (-399458, -199728)),
    ((-399458, -199728), (-399458, 299593)),
    ((-199728, 0), (-199728, -199728)),
    ((-199728, -199728), (0, -199728)),
    ((0, -199728), (0, 299593)),
    ((199728, 299593), (199728, -171196)),
    ((199728, -171196), (237177, -208645)),
    ((237177, -208645), (319565, -171196)),
];
const THING_TRIANGLE: [MLine; 3] = [
    ((-524288, -734000), (1048576, 0)),
    ((1048576, 0), (-524288, 734000)),
    ((-524288, 734000), (-524288, -734000)),
];

#[derive(Default)]
pub struct AmState {
    stopped: bool,
    lastlevel: i32,
    lastepisode: i32,
    m_x: i32,
    m_y: i32,
    m_w: i32,
    m_h: i32,
    m_x2: i32,
    m_y2: i32,
    min_x: i32,
    min_y: i32,
    max_x: i32,
    max_y: i32,
    min_scale: i32,
    max_scale: i32,
    scale_mtof: i32,
    scale_ftom: i32,
    old_m_x: i32,
    old_m_y: i32,
    old_m_w: i32,
    old_m_h: i32,
    paninc_x: i32,
    paninc_y: i32,
    mtof_zoommul: i32,
    ftom_zoommul: i32,
    followplayer: bool,
    grid: bool,
    pub(crate) cheating: i32,
    bigstate: bool,
    oldloc_x: i32,
    oldloc_y: i32,
    markpoints: [(i32, i32); 10],
    markpointnum: usize,
    plr: usize,
    cheat_pos: usize,
    marknums: [usize; 10],
}

impl Game {
    pub(crate) fn am_init(&mut self) {
        let mut a = AmState::default();
        a.stopped = true;
        a.lastlevel = -1;
        a.lastepisode = -1;
        a.followplayer = true;
        a.mtof_zoommul = FRACUNIT;
        a.ftom_zoommul = FRACUNIT;
        a.markpoints = [(-1, 0); 10];
        for i in 0..10 {
            a.marknums[i] = self.lump_num(&format!("AMMNUM{}", i));
        }
        self.ui.am = a;
    }

    fn ftom(&self, x: i32) -> i32 {
        fixed_mul(x << 16, self.ui.am.scale_ftom)
    }
    fn mtof(&self, x: i32) -> i32 {
        fixed_mul(x, self.ui.am.scale_mtof) >> 16
    }
    fn cxmtof(&self, x: i32) -> i32 {
        self.mtof(x.wrapping_sub(self.ui.am.m_x))
    }
    fn cymtof(&self, y: i32) -> i32 {
        F_H - self.mtof(y.wrapping_sub(self.ui.am.m_y))
    }

    fn am_plr_pos(&self) -> Option<(i32, i32, u32)> {
        let m = self.players[self.ui.am.plr].mo?;
        let m = &self.mobjs[m as usize];
        Some((m.x, m.y, m.angle))
    }

    fn am_find_min_max(&mut self) {
        let (mut min_x, mut min_y) = (i32::MAX, i32::MAX);
        let (mut max_x, mut max_y) = (-i32::MAX, -i32::MAX);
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
        let max_w = max_x.wrapping_sub(min_x);
        let max_h = max_y.wrapping_sub(min_y);
        let a = fixed_div(F_W << FRACBITS, max_w);
        let b = fixed_div(F_H << FRACBITS, max_h);
        let am = &mut self.ui.am;
        am.min_x = min_x;
        am.min_y = min_y;
        am.max_x = max_x;
        am.max_y = max_y;
        am.min_scale = if a < b { a } else { b };
        am.max_scale = fixed_div(F_H << FRACBITS, 2 * PLAYERRADIUS);
    }

    fn am_activate_new_scale(&mut self) {
        self.ui.am.m_x = self.ui.am.m_x.wrapping_add(self.ui.am.m_w / 2);
        self.ui.am.m_y = self.ui.am.m_y.wrapping_add(self.ui.am.m_h / 2);
        self.ui.am.m_w = self.ftom(F_W);
        self.ui.am.m_h = self.ftom(F_H);
        let a = &mut self.ui.am;
        a.m_x = a.m_x.wrapping_sub(a.m_w / 2);
        a.m_y = a.m_y.wrapping_sub(a.m_h / 2);
        a.m_x2 = a.m_x.wrapping_add(a.m_w);
        a.m_y2 = a.m_y.wrapping_add(a.m_h);
    }

    fn am_set_scale(&mut self, s: i32) {
        self.ui.am.scale_mtof = s;
        self.ui.am.scale_ftom = fixed_div(FRACUNIT, s);
    }

    fn am_change_window_loc(&mut self) {
        let a = &mut self.ui.am;
        if a.paninc_x != 0 || a.paninc_y != 0 {
            a.followplayer = false;
            a.oldloc_x = i32::MAX;
        }
        a.m_x = a.m_x.wrapping_add(a.paninc_x);
        a.m_y = a.m_y.wrapping_add(a.paninc_y);
        if a.m_x + a.m_w / 2 > a.max_x {
            a.m_x = a.max_x - a.m_w / 2;
        } else if a.m_x + a.m_w / 2 < a.min_x {
            a.m_x = a.min_x - a.m_w / 2;
        }
        if a.m_y + a.m_h / 2 > a.max_y {
            a.m_y = a.max_y - a.m_h / 2;
        } else if a.m_y + a.m_h / 2 < a.min_y {
            a.m_y = a.min_y - a.m_h / 2;
        }
        a.m_x2 = a.m_x.wrapping_add(a.m_w);
        a.m_y2 = a.m_y.wrapping_add(a.m_h);
    }

    fn am_start(&mut self) {
        if !self.ui.am.stopped {
            self.am_stop();
        }
        self.ui.am.stopped = false;
        if self.ui.am.lastlevel != self.gamemap || self.ui.am.lastepisode != self.gameepisode {
            // level init
            self.ui.am.markpoints = [(-1, 0); 10];
            self.ui.am.markpointnum = 0;
            self.am_find_min_max();
            let mut s = fixed_div(self.ui.am.min_scale, 45875);
            if s > self.ui.am.max_scale {
                s = self.ui.am.min_scale;
            }
            self.am_set_scale(s);
            self.ui.am.lastlevel = self.gamemap;
            self.ui.am.lastepisode = self.gameepisode;
        }
        // init variables
        self.automapactive = true;
        self.ui.am.oldloc_x = i32::MAX;
        self.ui.am.paninc_x = 0;
        self.ui.am.paninc_y = 0;
        self.ui.am.ftom_zoommul = FRACUNIT;
        self.ui.am.mtof_zoommul = FRACUNIT;
        self.ui.am.m_w = self.ftom(F_W);
        self.ui.am.m_h = self.ftom(F_H);
        let mut pnum = self.consoleplayer;
        if !self.playeringame[pnum] {
            pnum = (0..MAXPLAYERS).find(|&i| self.playeringame[i]).unwrap_or(0);
        }
        self.ui.am.plr = pnum;
        let (px, py, _) = self.am_plr_pos().unwrap_or((0, 0, 0));
        let a = &mut self.ui.am;
        a.m_x = px.wrapping_sub(a.m_w / 2);
        a.m_y = py.wrapping_sub(a.m_h / 2);
        self.am_change_window_loc();
        let a = &mut self.ui.am;
        a.old_m_x = a.m_x;
        a.old_m_y = a.m_y;
        a.old_m_w = a.m_w;
        a.old_m_h = a.m_h;
        // the status bar is drawn completely
        self.ui.st_force_refresh();
    }

    pub fn am_stop(&mut self) {
        self.automapactive = false;
        // closing feeds the cheats a key with the code 0 (§3.2)
        self.cheat_responder(0);
        self.ui.am.stopped = true;
    }

    fn am_check_iddt(&mut self, key: i32) -> bool {
        if self.deathmatch != 0 && self.version > GameVersion::V1_8 {
            return false;
        }
        let code = self.cheat_codes.get("iddt").cloned().unwrap_or_else(|| b"iddt".to_vec());
        if code.is_empty() {
            return false;
        }
        let k = key as u8;
        let pos = self.ui.am.cheat_pos;
        if pos < code.len() && k == code[pos] {
            self.ui.am.cheat_pos += 1;
        } else {
            self.ui.am.cheat_pos = 0;
        }
        if self.ui.am.cheat_pos >= code.len() {
            self.ui.am.cheat_pos = 0;
            return true;
        }
        false
    }

    pub fn am_responder(&mut self, ev: &Event) -> bool {
        let mut rc = false;
        if !self.automapactive {
            if ev.kind == EvType::KeyDown && ev.data1 == KEY_TAB {
                self.am_start();
                self.viewactive = false;
                rc = true;
            }
        } else if ev.kind == EvType::KeyDown {
            rc = true;
            let plr = self.ui.am.plr;
            let follow = self.ui.am.followplayer;
            match ev.data1 {
                KEY_RIGHTARROW | KEY_LEFTARROW if !follow => {
                    let v = self.ftom(4);
                    self.ui.am.paninc_x = if ev.data1 == KEY_RIGHTARROW { v } else { -v };
                }
                KEY_UPARROW | KEY_DOWNARROW if !follow => {
                    let v = self.ftom(4);
                    self.ui.am.paninc_y = if ev.data1 == KEY_UPARROW { v } else { -v };
                }
                KEY_RIGHTARROW | KEY_LEFTARROW | KEY_UPARROW | KEY_DOWNARROW => rc = false,
                KEY_MINUS => {
                    self.ui.am.mtof_zoommul = ZOOM_OUT;
                    self.ui.am.ftom_zoommul = ZOOM_IN;
                }
                KEY_EQUALS => {
                    self.ui.am.mtof_zoommul = ZOOM_IN;
                    self.ui.am.ftom_zoommul = ZOOM_OUT;
                }
                KEY_TAB => {
                    self.ui.am.bigstate = false;
                    self.viewactive = true;
                    self.am_stop();
                }
                k if k == b'0' as i32 => {
                    self.ui.am.bigstate = !self.ui.am.bigstate;
                    if self.ui.am.bigstate {
                        let a = &mut self.ui.am;
                        a.old_m_x = a.m_x;
                        a.old_m_y = a.m_y;
                        a.old_m_w = a.m_w;
                        a.old_m_h = a.m_h;
                        let s = self.ui.am.min_scale;
                        self.am_set_scale(s);
                        self.am_activate_new_scale();
                    } else {
                        let pos = self.am_plr_pos();
                        let a = &mut self.ui.am;
                        a.m_w = a.old_m_w;
                        a.m_h = a.old_m_h;
                        if !a.followplayer {
                            a.m_x = a.old_m_x;
                            a.m_y = a.old_m_y;
                        } else {
                            let (px, py, _) = pos.unwrap_or((0, 0, 0));
                            a.m_x = px.wrapping_sub(a.m_w / 2);
                            a.m_y = py.wrapping_sub(a.m_h / 2);
                        }
                        a.m_x2 = a.m_x.wrapping_add(a.m_w);
                        a.m_y2 = a.m_y.wrapping_add(a.m_h);
                        let s = fixed_div(F_W << FRACBITS, a.m_w);
                        self.am_set_scale(s);
                    }
                }
                k if k == b'f' as i32 => {
                    self.ui.am.followplayer = !self.ui.am.followplayer;
                    self.ui.am.oldloc_x = i32::MAX;
                    let t = if self.ui.am.followplayer { "follow mode on" } else { "follow mode off" };
                    self.players[plr].message = Some(self.text(t));
                }
                k if k == b'g' as i32 => {
                    self.ui.am.grid = !self.ui.am.grid;
                    let t = if self.ui.am.grid { "grid on" } else { "grid off" };
                    self.players[plr].message = Some(self.text(t));
                }
                k if k == b'm' as i32 => {
                    let n = self.ui.am.markpointnum;
                    self.players[plr].message = Some(format!("{} {}", self.text("marked spot"), n));
                    let a = &mut self.ui.am;
                    a.markpoints[n] = (a.m_x.wrapping_add(a.m_w / 2), a.m_y.wrapping_add(a.m_h / 2));
                    a.markpointnum = (n + 1) % 10;
                }
                k if k == b'c' as i32 => {
                    self.ui.am.markpoints = [(-1, 0); 10];
                    self.ui.am.markpointnum = 0;
                    self.players[plr].message = Some(self.text("marks cleared"));
                }
                _ => rc = false,
            }
            if self.am_check_iddt(ev.data1) {
                rc = false;
                self.ui.am.cheating = (self.ui.am.cheating + 1) % 3;
            }
        } else if ev.kind == EvType::KeyUp {
            rc = false;
            let follow = self.ui.am.followplayer;
            match ev.data1 {
                KEY_RIGHTARROW | KEY_LEFTARROW if !follow => self.ui.am.paninc_x = 0,
                KEY_UPARROW | KEY_DOWNARROW if !follow => self.ui.am.paninc_y = 0,
                KEY_MINUS | KEY_EQUALS => {
                    self.ui.am.mtof_zoommul = FRACUNIT;
                    self.ui.am.ftom_zoommul = FRACUNIT;
                }
                _ => {}
            }
        }
        rc
    }

    pub fn am_ticker(&mut self) {
        if !self.automapactive {
            return;
        }
        if self.ui.am.followplayer {
            if let Some((px, py, _)) = self.am_plr_pos() {
                if self.ui.am.oldloc_x != px || self.ui.am.oldloc_y != py {
                    let fx = self.ftom(self.mtof(px));
                    let fy = self.ftom(self.mtof(py));
                    let a = &mut self.ui.am;
                    a.m_x = fx.wrapping_sub(a.m_w / 2);
                    a.m_y = fy.wrapping_sub(a.m_h / 2);
                    a.m_x2 = a.m_x.wrapping_add(a.m_w);
                    a.m_y2 = a.m_y.wrapping_add(a.m_h);
                    a.oldloc_x = px;
                    a.oldloc_y = py;
                }
            }
        }
        if self.ui.am.ftom_zoommul != FRACUNIT {
            let s = fixed_mul(self.ui.am.scale_mtof, self.ui.am.mtof_zoommul);
            self.am_set_scale(s);
            if s < self.ui.am.min_scale {
                let m = self.ui.am.min_scale;
                self.am_set_scale(m);
            } else if s > self.ui.am.max_scale {
                let m = self.ui.am.max_scale;
                self.am_set_scale(m);
            }
            self.am_activate_new_scale();
        }
        if self.ui.am.paninc_x != 0 || self.ui.am.paninc_y != 0 {
            self.am_change_window_loc();
        }
    }

    // ---------------- drawing ----------------

    fn am_outcode(x: i32, y: i32) -> i32 {
        let mut oc = 0;
        if y < 0 {
            oc |= 8;
        } else if y >= F_H {
            oc |= 4;
        }
        if x < 0 {
            oc |= 1;
        } else if x >= F_W {
            oc |= 2;
        }
        oc
    }

    /// §3.7
    fn am_draw_mline(&mut self, l: MLine, color: u8) {
        let a = &self.ui.am;
        let ((ax, ay), (bx, by)) = l;
        let mut o1 = 0;
        let mut o2 = 0;
        if ay > a.m_y2 {
            o1 = 8;
        } else if ay < a.m_y {
            o1 = 4;
        }
        if by > a.m_y2 {
            o2 = 8;
        } else if by < a.m_y {
            o2 = 4;
        }
        if o1 & o2 != 0 {
            return;
        }
        if ax < a.m_x {
            o1 |= 1;
        } else if ax > a.m_x2 {
            o1 |= 2;
        }
        if bx < a.m_x {
            o2 |= 1;
        } else if bx > a.m_x2 {
            o2 |= 2;
        }
        if o1 & o2 != 0 {
            return;
        }
        let (mut fax, mut fay, mut fbx, mut fby) = (self.cxmtof(ax), self.cymtof(ay), self.cxmtof(bx), self.cymtof(by));
        o1 = Self::am_outcode(fax, fay);
        o2 = Self::am_outcode(fbx, fby);
        if o1 & o2 != 0 {
            return;
        }
        while o1 | o2 != 0 {
            let outside = if o1 != 0 { o1 } else { o2 };
            let (tx, ty);
            if outside & 8 != 0 {
                let dy = fay.wrapping_sub(fby);
                let dx = fbx.wrapping_sub(fax);
                if dy == 0 {
                    return;
                }
                tx = fax.wrapping_add(dx.wrapping_mul(fay) / dy);
                ty = 0;
            } else if outside & 4 != 0 {
                let dy = fay.wrapping_sub(fby);
                let dx = fbx.wrapping_sub(fax);
                if dy == 0 {
                    return;
                }
                tx = fax.wrapping_add(dx.wrapping_mul(fay - F_H) / dy);
                ty = F_H - 1;
            } else if outside & 2 != 0 {
                let dy = fby.wrapping_sub(fay);
                let dx = fbx.wrapping_sub(fax);
                if dx == 0 {
                    return;
                }
                ty = fay.wrapping_add(dy.wrapping_mul(F_W - 1 - fax) / dx);
                tx = F_W - 1;
            } else {
                let dy = fby.wrapping_sub(fay);
                let dx = fbx.wrapping_sub(fax);
                if dx == 0 {
                    return;
                }
                ty = fay.wrapping_add(dy.wrapping_mul(-fax) / dx);
                tx = 0;
            }
            if outside == o1 {
                fax = tx;
                fay = ty;
                o1 = Self::am_outcode(fax, fay);
            } else {
                fbx = tx;
                fby = ty;
                o2 = Self::am_outcode(fbx, fby);
            }
            if o1 & o2 != 0 {
                return;
            }
        }
        // pixels
        if fax < 0 || fax >= F_W || fay < 0 || fay >= F_H || fbx < 0 || fbx >= F_W || fby < 0 || fby >= F_H {
            return;
        }
        let dx = fbx - fax;
        let ax2 = 2 * dx.abs();
        let sx = if dx < 0 { -1 } else { 1 };
        let dy = fby - fay;
        let ay2 = 2 * dy.abs();
        let sy = if dy < 0 { -1 } else { 1 };
        let (mut x, mut y) = (fax, fay);
        if ax2 > ay2 {
            let mut d = ay2 - ax2 / 2;
            loop {
                self.screen[(y * F_W + x) as usize] = color;
                if x == fbx {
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
                self.screen[(y * F_W + x) as usize] = color;
                if y == fby {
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

    fn am_draw_character(&mut self, shape: &[MLine], angle: u32, color: u8, x: i32, y: i32) {
        let rot = |px: i32, py: i32| -> (i32, i32) {
            if angle == 0 {
                return (px, py);
            }
            let f = fine(angle);
            let (c, s) = (finecosine(f), finesine(f));
            (fixed_mul(px, c).wrapping_sub(fixed_mul(py, s)), fixed_mul(px, s).wrapping_add(fixed_mul(py, c)))
        };
        for &((ax, ay), (bx, by)) in shape {
            let (ax, ay) = rot(ax, ay);
            let (bx, by) = rot(bx, by);
            self.am_draw_mline(((ax.wrapping_add(x), ay.wrapping_add(y)), (bx.wrapping_add(x), by.wrapping_add(y))), color);
        }
    }

    pub(crate) fn am_drawer(&mut self) {
        if !self.automapactive {
            return;
        }
        for p in &mut self.screen[0..(F_W * F_H) as usize] {
            *p = 0;
        }
        // grid
        if self.ui.am.grid {
            let blk = 128 << FRACBITS;
            let a = &self.ui.am;
            let (m_x, m_y, m_w, m_h) = (a.m_x, a.m_y, a.m_w, a.m_h);
            let mut start = m_x;
            let r = m_x.wrapping_sub(self.level.bmaporgx) % blk;
            if r != 0 {
                start = start.wrapping_add(blk - r);
            }
            let end = m_x.wrapping_add(m_w);
            let mut x = start;
            while x < end {
                self.am_draw_mline(((x, m_y), (x, m_y.wrapping_add(m_h))), 104);
                x = x.wrapping_add(blk);
                if x < start {
                    break;
                }
            }
            let mut start = m_y;
            let r = m_y.wrapping_sub(self.level.bmaporgy) % blk;
            if r != 0 {
                start = start.wrapping_add(blk - r);
            }
            let end = m_y.wrapping_add(m_h);
            let mut y = start;
            while y < end {
                self.am_draw_mline(((m_x, y), (m_x.wrapping_add(m_w), y)), 104);
                y = y.wrapping_add(blk);
                if y < start {
                    break;
                }
            }
        }
        // walls
        let cheating = self.ui.am.cheating;
        let allmap = self.players[self.ui.am.plr].powers[PW_ALLMAP] != 0;
        for i in 0..self.level.lines.len() {
            let l = self.level.lines[i];
            let v1 = self.level.vertexes[l.v1];
            let v2 = self.level.vertexes[l.v2];
            let ml = ((v1.x, v1.y), (v2.x, v2.y));
            let color: Option<u8> = if cheating != 0 || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && cheating == 0 {
                    None
                } else {
                    match l.backsector {
                        None => Some(176),
                        Some(bs) => {
                            let fs = &self.level.sectors[l.frontsector];
                            let bs = &self.level.sectors[bs];
                            if l.special == 39 {
                                Some(184)
                            } else if l.flags & ML_SECRET != 0 {
                                Some(176)
                            } else if bs.floorheight != fs.floorheight {
                                Some(64)
                            } else if bs.ceilingheight != fs.ceilingheight {
                                Some(231)
                            } else if cheating != 0 {
                                Some(96)
                            } else {
                                None
                            }
                        }
                    }
                }
            } else if allmap && l.flags & ML_DONTDRAW == 0 {
                Some(99)
            } else {
                None
            };
            if let Some(c) = color {
                self.am_draw_mline(ml, c);
            }
        }
        // players
        let plr = self.ui.am.plr;
        if !self.netgame {
            if let Some((x, y, a)) = self.am_plr_pos() {
                if cheating != 0 {
                    self.am_draw_character(&CHEAT_ARROW, a, 209, x, y);
                } else {
                    self.am_draw_character(&PLAYER_ARROW, a, 209, x, y);
                }
            }
        } else {
            const COLORS: [u8; 4] = [112, 96, 64, 176];
            for i in 0..MAXPLAYERS {
                if self.deathmatch != 0 && !self.singledemo && i != plr {
                    continue;
                }
                if !self.playeringame[i] {
                    continue;
                }
                let p = &self.players[i];
                let color = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { COLORS[i] };
                if let Some(m) = p.mo {
                    let m = &self.mobjs[m as usize];
                    let (x, y, a) = (m.x, m.y, m.angle);
                    self.am_draw_character(&PLAYER_ARROW, a, color, x, y);
                }
            }
        }
        // things
        if cheating == 2 {
            for s in 0..self.level.numsectors {
                let mut t = self.level.sectors[s].thinglist;
                let mut guard = 0;
                while t >= 0 && guard < 100000 {
                    let m = &self.mobjs[t as usize];
                    let (x, y, a, next) = (m.x, m.y, m.angle, m.snext);
                    self.am_draw_character(&THING_TRIANGLE, a, 112, x, y);
                    t = next;
                    guard += 1;
                }
            }
        }
        // crosshair
        self.screen[((F_W * (F_H + 1)) / 2) as usize] = 96;
        // marks
        for i in 0..10 {
            let (mx, my) = self.ui.am.markpoints[i];
            if mx != -1 {
                let fx = self.cxmtof(mx);
                let fy = self.cymtof(my);
                if fx >= 0 && fx <= F_W - 5 && fy >= 0 && fy <= F_H - 6 {
                    let l = self.ui.am.marknums[i];
                    self.draw_patch(fx, fy, l);
                }
            }
        }
    }
}

impl crate::ui::Ui {
    pub(crate) fn st_force_refresh(&mut self) {
        self.st.force_refresh();
    }
}
