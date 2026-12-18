// Automap (chapter 10 §3).
use crate::fixed::*;
use crate::frontend::*;
use crate::game::*;
use crate::ui::Ui;

const F_W: i32 = 320;
const F_H: i32 = 168;
const PI: i32 = i32::MAX;

pub struct AmState {
    pub lastlevel: i32,
    pub lastepisode: i32,
    pub m_x: Fixed,
    pub m_y: Fixed,
    pub m_w: Fixed,
    pub m_h: Fixed,
    pub old_m_x: Fixed,
    pub old_m_y: Fixed,
    pub old_m_w: Fixed,
    pub old_m_h: Fixed,
    pub min_x: Fixed,
    pub min_y: Fixed,
    pub max_x: Fixed,
    pub max_y: Fixed,
    pub scale_mtof: Fixed,
    pub scale_ftom: Fixed,
    pub min_scale: Fixed,
    pub max_scale: Fixed,
    pub paninc: (Fixed, Fixed),
    pub mtof_zoommul: Fixed,
    pub ftom_zoommul: Fixed,
    pub oldloc: (Fixed, Fixed),
    pub follow: bool,
    pub grid: bool,
    pub bigstate: bool,
    pub cheating: i32,
    pub marks: [(Fixed, Fixed); 10],
    pub markpointnum: usize,
    pub cheat_pos: usize,
    pub feed_cheat_on_open: bool,
}

impl AmState {
    pub fn new() -> AmState {
        AmState {
            lastlevel: -1,
            lastepisode: -1,
            m_x: 0,
            m_y: 0,
            m_w: 0,
            m_h: 0,
            old_m_x: 0,
            old_m_y: 0,
            old_m_w: 0,
            old_m_h: 0,
            min_x: 0,
            min_y: 0,
            max_x: 0,
            max_y: 0,
            scale_mtof: 0x10000,
            scale_ftom: 0x10000,
            min_scale: 0,
            max_scale: 344064,
            paninc: (0, 0),
            mtof_zoommul: FRACUNIT,
            ftom_zoommul: FRACUNIT,
            oldloc: (PI, 0),
            follow: true,
            grid: false,
            bigstate: false,
            cheating: 0,
            marks: [(-1, -1); 10],
            markpointnum: 0,
            cheat_pos: 0,
            feed_cheat_on_open: false,
        }
    }
    fn mtof(&self, x: Fixed) -> i32 { fixed_mul(x, self.scale_mtof) >> 16 }
    fn ftom(&self, x: i32) -> Fixed { fixed_mul(x << 16, self.scale_ftom) }
    fn cx(&self, x: Fixed) -> i32 { self.mtof(x.wrapping_sub(self.m_x)) }
    fn cy(&self, y: Fixed) -> i32 { F_H - self.mtof(y.wrapping_sub(self.m_y)) }

    fn activate_new_scale(&mut self) {
        self.m_x += self.m_w / 2;
        self.m_y += self.m_h / 2;
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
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
        if self.paninc.0 != 0 || self.paninc.1 != 0 {
            self.follow = false;
            self.oldloc.0 = PI;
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

fn am_player(g: &Game) -> usize {
    if g.playeringame[g.consoleplayer] {
        return g.consoleplayer;
    }
    (0..4).find(|&i| g.playeringame[i]).unwrap_or(0)
}

impl Game {
    fn am_level_init(&mut self) {
        self.am.marks = [(-1, -1); 10];
        self.am.markpointnum = 0;
        let mut min_x = i32::MAX;
        let mut min_y = i32::MAX;
        let mut max_x = -i32::MAX;
        let mut max_y = -i32::MAX;
        for v in &self.lvl.vertexes {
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
        let am = &mut self.am;
        am.min_x = min_x;
        am.min_y = min_y;
        am.max_x = max_x;
        am.max_y = max_y;
        let max_w = max_x.wrapping_sub(min_x);
        let max_h = max_y.wrapping_sub(min_y);
        let a = fixed_div(F_W << FRACBITS, max_w);
        let b = fixed_div(F_H << FRACBITS, max_h);
        am.min_scale = if a < b { a } else { b };
        am.max_scale = fixed_div(F_H << FRACBITS, 2 * 16 * FRACUNIT);
        am.scale_mtof = fixed_div(am.min_scale, 45875);
        if am.scale_mtof > am.max_scale {
            am.scale_mtof = am.min_scale;
        }
        am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
    }

    pub fn am_start(&mut self) {
        if self.am.feed_cheat_on_open {
            self.am.feed_cheat_on_open = false;
            crate::cheat::cheat_key(self, 0);
        }
        if self.am.lastlevel != self.gamemap || self.am.lastepisode != self.gameepisode {
            self.am_level_init();
            self.am.lastlevel = self.gamemap;
            self.am.lastepisode = self.gameepisode;
        }
        self.automapactive = true;
        let am = &mut self.am;
        am.oldloc.0 = PI;
        am.paninc = (0, 0);
        am.ftom_zoommul = FRACUNIT;
        am.mtof_zoommul = FRACUNIT;
        am.m_w = am.ftom(F_W);
        am.m_h = am.ftom(F_H);
        let p = am_player(self);
        if let Some(mo) = self.players[p].mo {
            let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
            let am = &mut self.am;
            am.m_x = x - am.m_w / 2;
            am.m_y = y - am.m_h / 2;
        }
        let am = &mut self.am;
        am.change_window_loc();
        am.old_m_x = am.m_x;
        am.old_m_y = am.m_y;
        am.old_m_w = am.m_w;
        am.old_m_h = am.m_h;
        self.am_request_st_refresh = true;
    }

    /// The automap closes (not by a new or loaded game): feeds the cheats a key 0.
    pub fn am_stop(&mut self) {
        self.automapactive = false;
        crate::cheat::cheat_key(self, 0);
    }

    pub fn am_ticker(&mut self) {
        if !self.automapactive {
            return;
        }
        if self.am.follow {
            let p = am_player(self);
            if let Some(mo) = self.players[p].mo {
                let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
                let am = &mut self.am;
                if am.oldloc != (x, y) {
                    am.m_x = am.ftom(am.mtof(x)) - am.m_w / 2;
                    am.m_y = am.ftom(am.mtof(y)) - am.m_h / 2;
                    am.oldloc = (x, y);
                }
            }
        }
        let am = &mut self.am;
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
        if am.paninc.0 != 0 || am.paninc.1 != 0 {
            am.change_window_loc();
        }
    }
}

fn amap_cheat(g: &mut Game, key: i32) -> bool {
    if g.deathmatch != 0 {
        return false;
    }
    let seq = g.info.cheat("Map cheat").to_vec();
    if seq.is_empty() {
        return false;
    }
    let k = (key & 0xff) as u8;
    let k = k.to_ascii_lowercase();
    if k == seq[g.am.cheat_pos] {
        g.am.cheat_pos += 1;
        if g.am.cheat_pos == seq.len() {
            g.am.cheat_pos = 0;
            return true;
        }
    } else {
        g.am.cheat_pos = 0;
    }
    false
}

pub fn responder(g: &mut Game, ui: &mut Ui, ev: Ev) -> bool {
    let _ = ui;
    if !g.automapactive {
        if let Ev::KeyDown(KEY_TAB) = ev {
            g.am_start();
            g.viewactive = false;
            return true;
        }
        return false;
    }
    match ev {
        Ev::KeyDown(key) => {
            let mut rc = true;
            let cp = g.consoleplayer;
            let panstep = g.am.ftom(4);
            match key {
                KEY_RIGHTARROW => {
                    if !g.am.follow {
                        g.am.paninc.0 = panstep
                    } else {
                        rc = false
                    }
                }
                KEY_LEFTARROW => {
                    if !g.am.follow {
                        g.am.paninc.0 = -panstep
                    } else {
                        rc = false
                    }
                }
                KEY_UPARROW => {
                    if !g.am.follow {
                        g.am.paninc.1 = panstep
                    } else {
                        rc = false
                    }
                }
                KEY_DOWNARROW => {
                    if !g.am.follow {
                        g.am.paninc.1 = -panstep
                    } else {
                        rc = false
                    }
                }
                k if k == '-' as i32 => {
                    g.am.mtof_zoommul = 64250;
                    g.am.ftom_zoommul = 66846;
                }
                k if k == '=' as i32 => {
                    g.am.mtof_zoommul = 66846;
                    g.am.ftom_zoommul = 64250;
                }
                KEY_TAB => {
                    g.am.bigstate = false;
                    g.viewactive = true;
                    g.am_closed_by_key = true;
                    // the map closes, then the Tab is also offered to the map cheat below
                    g.am_stop();
                }
                k if k == '0' as i32 => {
                    let am = &mut g.am;
                    am.bigstate = !am.bigstate;
                    if am.bigstate {
                        am.old_m_x = am.m_x;
                        am.old_m_y = am.m_y;
                        am.old_m_w = am.m_w;
                        am.old_m_h = am.m_h;
                        am.min_out();
                    } else {
                        am.m_w = am.old_m_w;
                        am.m_h = am.old_m_h;
                        if !am.follow {
                            am.m_x = am.old_m_x;
                            am.m_y = am.old_m_y;
                        } else {
                            let p = am_player(g);
                            if let Some(mo) = g.players[p].mo {
                                let (x, y) = (g.mobjs[mo].x, g.mobjs[mo].y);
                                let am = &mut g.am;
                                am.m_x = x - am.m_w / 2;
                                am.m_y = y - am.m_h / 2;
                            }
                        }
                        let am = &mut g.am;
                        am.scale_mtof = fixed_div(F_W << FRACBITS, am.m_w);
                        am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
                    }
                }
                k if k == 'f' as i32 => {
                    g.am.follow = !g.am.follow;
                    g.am.oldloc.0 = PI;
                    g.players[cp].message = Some(g.text(if g.am.follow { "follow mode on" } else { "follow mode off" }));
                }
                k if k == 'g' as i32 => {
                    g.am.grid = !g.am.grid;
                    g.players[cp].message = Some(g.text(if g.am.grid { "grid on" } else { "grid off" }));
                }
                k if k == 'm' as i32 => {
                    g.players[cp].message = Some(format!("{} {}", g.text("marked spot"), g.am.markpointnum));
                    let am = &mut g.am;
                    am.marks[am.markpointnum] = (am.m_x + am.m_w / 2, am.m_y + am.m_h / 2);
                    am.markpointnum = (am.markpointnum + 1) % 10;
                }
                k if k == 'c' as i32 => {
                    g.am.marks = [(-1, -1); 10];
                    g.am.markpointnum = 0;
                    g.players[cp].message = Some(g.text("marks cleared"));
                }
                _ => rc = false,
            }
            if amap_cheat(g, key) {
                rc = false;
                g.am.cheating = (g.am.cheating + 1) % 3;
            }
            rc
        }
        Ev::KeyUp(key) => {
            match key {
                KEY_RIGHTARROW | KEY_LEFTARROW => {
                    if !g.am.follow {
                        g.am.paninc.0 = 0
                    }
                }
                KEY_UPARROW | KEY_DOWNARROW => {
                    if !g.am.follow {
                        g.am.paninc.1 = 0
                    }
                }
                k if k == '-' as i32 || k == '=' as i32 => {
                    g.am.mtof_zoommul = FRACUNIT;
                    g.am.ftom_zoommul = FRACUNIT;
                }
                _ => {}
            }
            false
        }
    }
}

const TOP: i32 = 1;
const BOTTOM: i32 = 2;
const LEFT: i32 = 4;
const RIGHT: i32 = 8;

fn outcode(x: i32, y: i32) -> i32 {
    let mut oc = 0;
    if y < 0 {
        oc |= TOP;
    } else if y >= F_H {
        oc |= BOTTOM;
    }
    if x < 0 {
        oc |= LEFT;
    } else if x >= F_W {
        oc |= RIGHT;
    }
    oc
}

fn draw_mline(ui: &mut Ui, am: &AmState, a: (Fixed, Fixed), b: (Fixed, Fixed), color: u8) {
    let m_x2 = am.m_x + am.m_w;
    let m_y2 = am.m_y + am.m_h;
    let mut o1 = 0;
    let mut o2 = 0;
    if a.1 > m_y2 {
        o1 = TOP;
    } else if a.1 < am.m_y {
        o1 = BOTTOM;
    }
    if b.1 > m_y2 {
        o2 = TOP;
    } else if b.1 < am.m_y {
        o2 = BOTTOM;
    }
    if o1 & o2 != 0 {
        return;
    }
    if a.0 < am.m_x {
        o1 |= LEFT;
    } else if a.0 > m_x2 {
        o1 |= RIGHT;
    }
    if b.0 < am.m_x {
        o2 |= LEFT;
    } else if b.0 > m_x2 {
        o2 |= RIGHT;
    }
    if o1 & o2 != 0 {
        return;
    }
    let mut fa = (am.cx(a.0), am.cy(a.1));
    let mut fb = (am.cx(b.0), am.cy(b.1));
    o1 = outcode(fa.0, fa.1);
    o2 = outcode(fb.0, fb.1);
    if o1 & o2 != 0 {
        return;
    }
    while o1 | o2 != 0 {
        let outside = if o1 != 0 { o1 } else { o2 };
        let tmp;
        if outside & TOP != 0 {
            let dy = fa.1 - fb.1;
            let dx = fb.0 - fa.0;
            tmp = (fa.0 + (dx * fa.1) / dy, 0);
        } else if outside & BOTTOM != 0 {
            let dy = fa.1 - fb.1;
            let dx = fb.0 - fa.0;
            tmp = (fa.0 + (dx * (fa.1 - F_H)) / dy, F_H - 1);
        } else if outside & RIGHT != 0 {
            let dy = fb.1 - fa.1;
            let dx = fb.0 - fa.0;
            tmp = (F_W - 1, fa.1 + (dy * (F_W - 1 - fa.0)) / dx);
        } else {
            let dy = fb.1 - fa.1;
            let dx = fb.0 - fa.0;
            tmp = (0, fa.1 + (dy * (-fa.0)) / dx);
        }
        if outside == o1 {
            fa = tmp;
            o1 = outcode(fa.0, fa.1);
        } else {
            fb = tmp;
            o2 = outcode(fb.0, fb.1);
        }
        if o1 & o2 != 0 {
            return;
        }
    }
    // Bresenham
    let dx = fb.0 - fa.0;
    let ax = 2 * dx.abs();
    let sx = if dx < 0 { -1 } else { 1 };
    let dy = fb.1 - fa.1;
    let ay = 2 * dy.abs();
    let sy = if dy < 0 { -1 } else { 1 };
    let (mut x, mut y) = fa;
    let mut put = |x: i32, y: i32| {
        if (0..F_W).contains(&x) && (0..F_H).contains(&y) {
            ui.r.screen[(y * 320 + x) as usize] = color;
        }
    };
    if ax > ay {
        let mut d = ay - ax / 2;
        loop {
            put(x, y);
            if x == fb.0 {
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
            put(x, y);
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

const ARROW: [((i32, i32), (i32, i32)); 7] = [
    ((-1048576, 0), (1198372, 0)),
    ((1198372, 0), (599186, 299593)),
    ((1198372, 0), (599186, -299593)),
    ((-1048576, 0), (-1348168, 299593)),
    ((-1048576, 0), (-1348168, -299593)),
    ((-748983, 0), (-1048576, 299593)),
    ((-748983, 0), (-1048576, -299593)),
];

const CHEAT_ARROW: [((i32, i32), (i32, i32)); 16] = [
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

const TRIANGLE: [((i32, i32), (i32, i32)); 3] = [((-524288, -734000), (1048576, 0)), ((1048576, 0), (-524288, 734000)), ((-524288, 734000), (-524288, -734000))];

fn rotate(p: (i32, i32), a: Angle) -> (i32, i32) {
    let f = fine(a);
    let x = fixed_mul(p.0, finecosine(f)).wrapping_sub(fixed_mul(p.1, finesine(f)));
    let y = fixed_mul(p.0, finesine(f)).wrapping_add(fixed_mul(p.1, finecosine(f)));
    (x, y)
}

fn draw_character(ui: &mut Ui, am: &AmState, lines: &[((i32, i32), (i32, i32))], angle: Angle, color: u8, x: Fixed, y: Fixed) {
    for &(a, b) in lines {
        let (mut a, mut b) = (a, b);
        if angle != 0 {
            a = rotate(a, angle);
            b = rotate(b, angle);
        }
        draw_mline(ui, am, (a.0.wrapping_add(x), a.1.wrapping_add(y)), (b.0.wrapping_add(x), b.1.wrapping_add(y)), color);
    }
}

pub fn draw(ui: &mut Ui, g: &Game) {
    let am = &g.am;
    for i in 0..(320 * 168) {
        ui.r.screen[i] = 0;
    }
    if am.grid {
        let unit = 128 << FRACBITS;
        let mut start = am.m_x;
        let r = (start - g.lvl.bmaporgx) % unit;
        if r != 0 {
            start += unit - r;
        }
        let end = am.m_x + am.m_w;
        let mut x = start;
        while x < end {
            draw_mline(ui, am, (x, am.m_y), (x, am.m_y + am.m_h), 104);
            x += unit;
        }
        let mut start = am.m_y;
        let r = (start - g.lvl.bmaporgy) % unit;
        if r != 0 {
            start += unit - r;
        }
        let end = am.m_y + am.m_h;
        let mut y = start;
        while y < end {
            draw_mline(ui, am, (am.m_x, y), (am.m_x + am.m_w, y), 104);
            y += unit;
        }
    }
    let pl = am_player(g);
    let allmap = g.players[pl].powers[PW_ALLMAP] != 0;
    for l in &g.lvl.lines {
        let v1 = l.v1;
        let v2 = l.v2;
        let (a, b) = ((v1.x, v1.y), (v2.x, v2.y));
        if am.cheating != 0 || l.flags & ML_MAPPED != 0 {
            if l.flags & ML_DONTDRAW != 0 && am.cheating == 0 {
                continue;
            }
            match l.backsector {
                None => draw_mline(ui, am, a, b, 176),
                Some(bs) => {
                    let fs = l.frontsector;
                    let (f, bk) = (&g.lvl.sectors[fs], &g.lvl.sectors[bs]);
                    if l.special == 39 {
                        draw_mline(ui, am, a, b, 184);
                    } else if l.flags & ML_SECRET != 0 {
                        draw_mline(ui, am, a, b, 176);
                    } else if bk.floorheight != f.floorheight {
                        draw_mline(ui, am, a, b, 64);
                    } else if bk.ceilingheight != f.ceilingheight {
                        draw_mline(ui, am, a, b, 231);
                    } else if am.cheating != 0 {
                        draw_mline(ui, am, a, b, 96);
                    }
                }
            }
        } else if allmap && l.flags & ML_DONTDRAW == 0 {
            draw_mline(ui, am, a, b, 99);
        }
    }
    // players
    if !g.netgame {
        if let Some(mo) = g.players[pl].mo {
            let m = &g.mobjs[mo];
            let shape: &[_] = if am.cheating != 0 { &CHEAT_ARROW } else { &ARROW };
            draw_character(ui, am, shape, m.angle, 209, m.x, m.y);
        }
    } else {
        const COLORS: [u8; 4] = [112, 96, 64, 176];
        for i in 0..4 {
            if g.deathmatch != 0 && !g.singledemo && i != pl {
                continue;
            }
            if !g.playeringame[i] {
                continue;
            }
            let Some(mo) = g.players[i].mo else { continue };
            let color = if g.players[i].powers[PW_INVISIBILITY] != 0 { 246 } else { COLORS[i] };
            let m = &g.mobjs[mo];
            draw_character(ui, am, &ARROW, m.angle, color, m.x, m.y);
        }
    }
    if am.cheating == 2 {
        for s in 0..g.lvl.numsectors {
            let mut t = g.lvl.sectors[s].thinglist;
            while let Some(id) = t {
                let m = &g.mobjs[id];
                draw_character(ui, am, &TRIANGLE, m.angle, 112, m.x, m.y);
                t = m.snext;
            }
        }
    }
    ui.r.screen[84 * 320 + 160] = 96;
    for i in 0..10 {
        let (mx, my) = am.marks[i];
        if mx != -1 {
            let fx = am.cx(mx);
            let fy = am.cy(my);
            if fx >= 0 && fx <= F_W - 5 && fy >= 0 && fy <= F_H - 6 {
                ui.draw(g, &format!("AMMNUM{}", i), fx, fy);
            }
        }
    }
}
