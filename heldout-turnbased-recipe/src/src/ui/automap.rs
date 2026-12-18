//! Automap (chapter 10 §3).

use crate::draw::video;
use crate::game::fixed::*;
use crate::game::input::*;
use crate::game::level::*;
use crate::game::*;

const F_W: i32 = 320;
const F_H: i32 = 168;
const MAXINT: i32 = i32::MAX;

type Ln = ((i32, i32), (i32, i32));

const PLAYER_ARROW: [Ln; 7] = [
    ((-1048576, 0), (1198372, 0)),
    ((1198372, 0), (599186, 299593)),
    ((1198372, 0), (599186, -299593)),
    ((-1048576, 0), (-1348168, 299593)),
    ((-1048576, 0), (-1348168, -299593)),
    ((-748983, 0), (-1048576, 299593)),
    ((-748983, 0), (-1048576, -299593)),
];

const CHEAT_PLAYER_ARROW: [Ln; 16] = [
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

const THINTRIANGLE: [Ln; 3] = [((-524288, -734000), (1048576, 0)), ((1048576, 0), (-524288, 734000)), ((-524288, 734000), (-524288, -734000))];

pub struct Automap {
    pub active: bool,
    stopped: bool,
    lastlevel: i32,
    lastepisode: i32,
    pub followplayer: bool,
    pub grid: bool,
    pub cheating: i32,
    pub bigstate: bool,
    cheat_progress: usize,
    m_x: Fixed,
    m_y: Fixed,
    m_w: Fixed,
    m_h: Fixed,
    m_x2: Fixed,
    m_y2: Fixed,
    old_m_x: Fixed,
    old_m_y: Fixed,
    old_m_w: Fixed,
    old_m_h: Fixed,
    min_x: Fixed,
    min_y: Fixed,
    max_x: Fixed,
    max_y: Fixed,
    min_scale_mtof: Fixed,
    max_scale_mtof: Fixed,
    scale_mtof: Fixed,
    scale_ftom: Fixed,
    paninc: (Fixed, Fixed),
    mtof_zoommul: Fixed,
    ftom_zoommul: Fixed,
    f_oldloc: (Fixed, Fixed),
    markpoints: [(Fixed, Fixed); 10],
    markpointnum: usize,
    plr: usize,
}

impl Automap {
    pub fn new() -> Automap {
        Automap {
            active: false,
            stopped: true,
            lastlevel: -1,
            lastepisode: -1,
            followplayer: true,
            grid: false,
            cheating: 0,
            bigstate: false,
            cheat_progress: 0,
            m_x: 0,
            m_y: 0,
            m_w: 0,
            m_h: 0,
            m_x2: 0,
            m_y2: 0,
            old_m_x: 0,
            old_m_y: 0,
            old_m_w: 0,
            old_m_h: 0,
            min_x: 0,
            min_y: 0,
            max_x: 0,
            max_y: 0,
            min_scale_mtof: 0,
            max_scale_mtof: 0,
            scale_mtof: 0x10000,
            scale_ftom: 0x10000,
            paninc: (0, 0),
            mtof_zoommul: FRACUNIT,
            ftom_zoommul: FRACUNIT,
            f_oldloc: (MAXINT, 0),
            markpoints: [(-1, -1); 10],
            markpointnum: 0,
            plr: 0,
        }
    }

    fn ftom(&self, x: i32) -> Fixed {
        fixed_mul(x << 16, self.scale_ftom)
    }
    fn mtof(&self, x: Fixed) -> i32 {
        fixed_mul(x, self.scale_mtof) >> 16
    }
    fn cxmtof(&self, x: Fixed) -> i32 {
        self.mtof(x.wrapping_sub(self.m_x))
    }
    fn cymtof(&self, y: Fixed) -> i32 {
        F_H - self.mtof(y.wrapping_sub(self.m_y))
    }

    fn activate_new_scale(&mut self) {
        self.m_x += self.m_w / 2;
        self.m_y += self.m_h / 2;
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
        self.m_x -= self.m_w / 2;
        self.m_y -= self.m_h / 2;
        self.m_x2 = self.m_x + self.m_w;
        self.m_y2 = self.m_y + self.m_h;
    }

    fn save_scale_and_loc(&mut self) {
        self.old_m_x = self.m_x;
        self.old_m_y = self.m_y;
        self.old_m_w = self.m_w;
        self.old_m_h = self.m_h;
    }

    fn restore_scale_and_loc(&mut self, game: &Game) {
        self.m_w = self.old_m_w;
        self.m_h = self.old_m_h;
        if !self.followplayer {
            self.m_x = self.old_m_x;
            self.m_y = self.old_m_y;
        } else if let Some(mo) = game.players[self.plr].mo {
            self.m_x = game.mobjs[mo].x - self.m_w / 2;
            self.m_y = game.mobjs[mo].y - self.m_h / 2;
        }
        self.m_x2 = self.m_x + self.m_w;
        self.m_y2 = self.m_y + self.m_h;
        self.scale_mtof = fixed_div(F_W << FRACBITS, self.m_w);
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
    }

    fn min_out_window_scale(&mut self) {
        self.scale_mtof = self.min_scale_mtof;
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }

    fn max_out_window_scale(&mut self) {
        self.scale_mtof = self.max_scale_mtof;
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }

    fn find_min_max_boundaries(&mut self, game: &Game) {
        self.min_x = MAXINT;
        self.min_y = MAXINT;
        self.max_x = -MAXINT;
        self.max_y = -MAXINT;
        for v in &game.level.vertexes {
            if v.x < self.min_x {
                self.min_x = v.x;
            } else if v.x > self.max_x {
                self.max_x = v.x;
            }
            if v.y < self.min_y {
                self.min_y = v.y;
            } else if v.y > self.max_y {
                self.max_y = v.y;
            }
        }
        let max_w = self.max_x.wrapping_sub(self.min_x);
        let max_h = self.max_y.wrapping_sub(self.min_y);
        let a = fixed_div(F_W << FRACBITS, max_w);
        let b = fixed_div(F_H << FRACBITS, max_h);
        self.min_scale_mtof = if a < b { a } else { b };
        self.max_scale_mtof = fixed_div(F_H << FRACBITS, 2 * 16 * FRACUNIT);
    }

    fn level_init(&mut self, game: &Game) {
        self.markpoints = [(-1, -1); 10];
        self.markpointnum = 0;
        self.find_min_max_boundaries(game);
        self.scale_mtof = fixed_div(self.min_scale_mtof, 45875);
        if self.scale_mtof > self.max_scale_mtof {
            self.scale_mtof = self.min_scale_mtof;
        }
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
    }

    fn change_window_loc(&mut self) {
        if self.paninc.0 != 0 || self.paninc.1 != 0 {
            self.followplayer = false;
            self.f_oldloc.0 = MAXINT;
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
        self.m_x2 = self.m_x + self.m_w;
        self.m_y2 = self.m_y + self.m_h;
    }

    /// AM_Start. Returns true if AM_Stop had to run first (the cheats then get a key 0).
    pub fn start(&mut self, game: &mut Game) -> bool {
        let mut fed = false;
        if !self.stopped {
            self.stop();
            fed = true;
        }
        self.stopped = false;
        if self.lastlevel != game.gamemap || self.lastepisode != game.gameepisode {
            self.level_init(game);
            self.lastlevel = game.gamemap;
            self.lastepisode = game.gameepisode;
        }
        // AM_initVariables
        self.active = true;
        self.f_oldloc.0 = MAXINT;
        self.paninc = (0, 0);
        self.ftom_zoommul = FRACUNIT;
        self.mtof_zoommul = FRACUNIT;
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
        let mut pnum = game.consoleplayer;
        if !game.playeringame[pnum] {
            pnum = (0..MAXPLAYERS).find(|&i| game.playeringame[i]).unwrap_or(0);
        }
        self.plr = pnum;
        if let Some(mo) = game.players[pnum].mo {
            self.m_x = game.mobjs[mo].x - self.m_w / 2;
            self.m_y = game.mobjs[mo].y - self.m_h / 2;
        }
        self.change_window_loc();
        self.save_scale_and_loc();
        fed
    }

    /// AM_Stop (the caller feeds the cheats a key 0).
    pub fn stop(&mut self) {
        self.active = false;
        self.stopped = true;
    }

    /// Closing by a new or loaded game: without AM_Stop.
    pub fn close_silently(&mut self) {
        self.active = false;
    }

    /// AM_Responder. Returns (used, closed with the key).
    pub fn responder(&mut self, game: &mut Game, ev: &InputEvent) -> (bool, bool) {
        let mut rc = false;
        let mut closed = false;
        if !self.active {
            return (false, false);
        }
        match *ev {
            InputEvent::KeyDown(k) => {
                rc = true;
                let c = game.consoleplayer;
                match k {
                    KEY_RIGHTARROW => {
                        if !self.followplayer {
                            self.paninc.0 = self.ftom(4);
                        } else {
                            rc = false;
                        }
                    }
                    KEY_LEFTARROW => {
                        if !self.followplayer {
                            self.paninc.0 = -self.ftom(4);
                        } else {
                            rc = false;
                        }
                    }
                    KEY_UPARROW => {
                        if !self.followplayer {
                            self.paninc.1 = self.ftom(4);
                        } else {
                            rc = false;
                        }
                    }
                    KEY_DOWNARROW => {
                        if !self.followplayer {
                            self.paninc.1 = -self.ftom(4);
                        } else {
                            rc = false;
                        }
                    }
                    k if k == b'-' as i32 => {
                        self.mtof_zoommul = 64250;
                        self.ftom_zoommul = 66846;
                    }
                    k if k == b'=' as i32 => {
                        self.mtof_zoommul = 66846;
                        self.ftom_zoommul = 64250;
                    }
                    KEY_TAB => {
                        self.bigstate = false;
                        game.viewactive = true;
                        self.stop();
                        closed = true;
                    }
                    k if k == b'0' as i32 => {
                        self.bigstate = !self.bigstate;
                        if self.bigstate {
                            self.save_scale_and_loc();
                            self.min_out_window_scale();
                        } else {
                            self.restore_scale_and_loc(game);
                        }
                    }
                    k if k == b'f' as i32 => {
                        self.followplayer = !self.followplayer;
                        self.f_oldloc.0 = MAXINT;
                        let t = game.text(if self.followplayer { "follow mode on" } else { "follow mode off" });
                        game.player_message(c, &t);
                    }
                    k if k == b'g' as i32 => {
                        self.grid = !self.grid;
                        let t = game.text(if self.grid { "grid on" } else { "grid off" });
                        game.player_message(c, &t);
                    }
                    k if k == b'm' as i32 => {
                        let t = format!("{} {}", game.text("marked spot"), self.markpointnum);
                        game.player_message(c, &t);
                        self.markpoints[self.markpointnum] = (self.m_x + self.m_w / 2, self.m_y + self.m_h / 2);
                        self.markpointnum = (self.markpointnum + 1) % 10;
                    }
                    k if k == b'c' as i32 => {
                        self.markpoints = [(-1, -1); 10];
                        self.markpointnum = 0;
                        let t = game.text("marks cleared");
                        game.player_message(c, &t);
                    }
                    _ => rc = false,
                }
                if game.deathmatch == 0 && self.check_cheat(game, k) {
                    rc = false;
                    self.cheating = (self.cheating + 1) % 3;
                }
            }
            InputEvent::KeyUp(k) => {
                match k {
                    KEY_RIGHTARROW | KEY_LEFTARROW => {
                        if !self.followplayer {
                            self.paninc.0 = 0;
                        }
                    }
                    KEY_UPARROW | KEY_DOWNARROW => {
                        if !self.followplayer {
                            self.paninc.1 = 0;
                        }
                    }
                    k if k == b'-' as i32 || k == b'=' as i32 => {
                        self.mtof_zoommul = FRACUNIT;
                        self.ftom_zoommul = FRACUNIT;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        (rc, closed)
    }

    fn check_cheat(&mut self, game: &Game, key: i32) -> bool {
        let code = game.info.cheats.get("iddt").cloned().unwrap_or_else(|| b"iddt".to_vec());
        let key = (key as u8).to_ascii_lowercase();
        if self.cheat_progress < code.len() && key == code[self.cheat_progress] {
            self.cheat_progress += 1;
        } else {
            self.cheat_progress = 0;
        }
        if self.cheat_progress >= code.len() {
            self.cheat_progress = 0;
            return true;
        }
        false
    }

    /// AM_Ticker.
    pub fn ticker(&mut self, game: &Game) {
        if !self.active {
            return;
        }
        if self.followplayer {
            if let Some(mo) = game.players[self.plr].mo {
                let (x, y) = (game.mobjs[mo].x, game.mobjs[mo].y);
                if self.f_oldloc != (x, y) {
                    self.m_x = self.ftom(self.mtof(x)) - self.m_w / 2;
                    self.m_y = self.ftom(self.mtof(y)) - self.m_h / 2;
                    self.m_x2 = self.m_x + self.m_w;
                    self.m_y2 = self.m_y + self.m_h;
                    self.f_oldloc = (x, y);
                }
            }
        }
        if self.ftom_zoommul != FRACUNIT {
            self.scale_mtof = fixed_mul(self.scale_mtof, self.mtof_zoommul);
            self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
            if self.scale_mtof < self.min_scale_mtof {
                self.min_out_window_scale();
            } else if self.scale_mtof > self.max_scale_mtof {
                self.max_out_window_scale();
            } else {
                self.activate_new_scale();
            }
        }
        if self.paninc.0 != 0 || self.paninc.1 != 0 {
            self.change_window_loc();
        }
    }

    fn clip_mline(&self, ml: Ln) -> Option<((i32, i32), (i32, i32))> {
        const LEFT: i32 = 1;
        const RIGHT: i32 = 2;
        const BOTTOM: i32 = 4;
        const TOP: i32 = 8;
        let ((ax, ay), (bx, by)) = ml;
        let mut oc1 = 0;
        let mut oc2 = 0;
        if ay > self.m_y2 {
            oc1 = TOP;
        } else if ay < self.m_y {
            oc1 = BOTTOM;
        }
        if by > self.m_y2 {
            oc2 = TOP;
        } else if by < self.m_y {
            oc2 = BOTTOM;
        }
        if oc1 & oc2 != 0 {
            return None;
        }
        if ax < self.m_x {
            oc1 |= LEFT;
        } else if ax > self.m_x2 {
            oc1 |= RIGHT;
        }
        if bx < self.m_x {
            oc2 |= LEFT;
        } else if bx > self.m_x2 {
            oc2 |= RIGHT;
        }
        if oc1 & oc2 != 0 {
            return None;
        }
        let mut a = (self.cxmtof(ax), self.cymtof(ay));
        let mut b = (self.cxmtof(bx), self.cymtof(by));
        let outcode = |p: (i32, i32)| {
            let mut oc = 0;
            if p.1 < 0 {
                oc |= TOP;
            } else if p.1 >= F_H {
                oc |= BOTTOM;
            }
            if p.0 < 0 {
                oc |= LEFT;
            } else if p.0 >= F_W {
                oc |= RIGHT;
            }
            oc
        };
        oc1 = outcode(a);
        oc2 = outcode(b);
        if oc1 & oc2 != 0 {
            return None;
        }
        while oc1 | oc2 != 0 {
            let outside = if oc1 != 0 { oc1 } else { oc2 };
            let tmp;
            if outside & TOP != 0 {
                let dy = a.1 - b.1;
                let dx = b.0 - a.0;
                if dy == 0 {
                    return None;
                }
                tmp = (a.0 + dx.wrapping_mul(a.1) / dy, 0);
            } else if outside & BOTTOM != 0 {
                let dy = a.1 - b.1;
                let dx = b.0 - a.0;
                if dy == 0 {
                    return None;
                }
                tmp = (a.0 + dx.wrapping_mul(a.1 - F_H) / dy, F_H - 1);
            } else if outside & RIGHT != 0 {
                let dy = b.1 - a.1;
                let dx = b.0 - a.0;
                if dx == 0 {
                    return None;
                }
                tmp = (F_W - 1, a.1 + dy.wrapping_mul(F_W - 1 - a.0) / dx);
            } else {
                let dy = b.1 - a.1;
                let dx = b.0 - a.0;
                if dx == 0 {
                    return None;
                }
                tmp = (0, a.1 + dy.wrapping_mul(-a.0) / dx);
            }
            if outside == oc1 {
                a = tmp;
                oc1 = outcode(a);
            } else {
                b = tmp;
                oc2 = outcode(b);
            }
            if oc1 & oc2 != 0 {
                return None;
            }
        }
        Some((a, b))
    }

    fn draw_fline(screen: &mut [u8], a: (i32, i32), b: (i32, i32), color: u8) {
        if a.0 < 0 || a.0 >= F_W || a.1 < 0 || a.1 >= F_H || b.0 < 0 || b.0 >= F_W || b.1 < 0 || b.1 >= F_H {
            return;
        }
        let dx = b.0 - a.0;
        let ax = 2 * dx.abs();
        let sx = if dx < 0 { -1 } else { 1 };
        let dy = b.1 - a.1;
        let ay = 2 * dy.abs();
        let sy = if dy < 0 { -1 } else { 1 };
        let (mut x, mut y) = a;
        let mut put = |x: i32, y: i32| screen[(y * 320 + x) as usize] = color;
        if ax > ay {
            let mut d = ay - ax / 2;
            loop {
                put(x, y);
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
                put(x, y);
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

    fn draw_mline(&self, screen: &mut [u8], ml: Ln, color: u8) {
        if let Some((a, b)) = self.clip_mline(ml) {
            Self::draw_fline(screen, a, b, color);
        }
    }

    fn draw_line_character(&self, screen: &mut [u8], lines: &[Ln], angle: Angle, color: u8, x: Fixed, y: Fixed) {
        let rot = |(px, py): (i32, i32)| -> (i32, i32) {
            if angle == 0 {
                return (px + x, py + y);
            }
            let f = fine(angle);
            let (c, s) = (finecosine(f), finesine(f));
            let nx = fixed_mul(px, c) - fixed_mul(py, s);
            let ny = fixed_mul(px, s) + fixed_mul(py, c);
            (nx + x, ny + y)
        };
        for &(a, b) in lines {
            self.draw_mline(screen, (rot(a), rot(b)), color);
        }
    }

    /// AM_Drawer.
    pub fn drawer(&self, game: &Game, screen: &mut [u8]) {
        if !self.active {
            return;
        }
        for p in screen[..(F_W * F_H) as usize].iter_mut() {
            *p = 0;
        }
        if self.grid {
            let unit = 128 << FRACBITS;
            let mut start = self.m_x;
            let r = (start.wrapping_sub(game.level.bmaporgx)) % unit;
            if r != 0 {
                start += unit - r;
            }
            let end = self.m_x + self.m_w;
            let mut x = start;
            while x < end {
                self.draw_mline(screen, ((x, self.m_y), (x, self.m_y + self.m_h)), 104);
                x += unit;
            }
            let mut start = self.m_y;
            let r = (start.wrapping_sub(game.level.bmaporgy)) % unit;
            if r != 0 {
                start += unit - r;
            }
            let end = self.m_y + self.m_h;
            let mut y = start;
            while y < end {
                self.draw_mline(screen, ((self.m_x, y), (self.m_x + self.m_w, y)), 104);
                y += unit;
            }
        }
        // walls
        let plr = &game.players[self.plr];
        for l in &game.level.lines {
            let v1 = &game.level.vertexes[l.v1];
            let v2 = &game.level.vertexes[l.v2];
            let ml = ((v1.x, v1.y), (v2.x, v2.y));
            if self.cheating != 0 || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && self.cheating == 0 {
                    continue;
                }
                match l.backsector {
                    None => self.draw_mline(screen, ml, 176),
                    Some(bs) => {
                        let fs = &game.level.sectors[l.frontsector];
                        let bs = &game.level.sectors[bs];
                        if l.special == 39 {
                            self.draw_mline(screen, ml, 184);
                        } else if l.flags & ML_SECRET != 0 {
                            self.draw_mline(screen, ml, 176);
                        } else if bs.floorheight != fs.floorheight {
                            self.draw_mline(screen, ml, 64);
                        } else if bs.ceilingheight != fs.ceilingheight {
                            self.draw_mline(screen, ml, 231);
                        } else if self.cheating != 0 {
                            self.draw_mline(screen, ml, 96);
                        }
                    }
                }
            } else if plr.powers[PW_ALLMAP] != 0 && l.flags & ML_DONTDRAW == 0 {
                self.draw_mline(screen, ml, 99);
            }
        }
        // players
        if !game.netgame {
            if let Some(mo) = plr.mo {
                let m = &game.mobjs[mo];
                if self.cheating != 0 {
                    self.draw_line_character(screen, &CHEAT_PLAYER_ARROW, m.angle, 209, m.x, m.y);
                } else {
                    self.draw_line_character(screen, &PLAYER_ARROW, m.angle, 209, m.x, m.y);
                }
            }
        } else {
            let colors = [112u8, 96, 64, 176];
            for i in 0..MAXPLAYERS {
                let p = &game.players[i];
                if (game.deathmatch != 0 && !game.gl.singledemo) && i != self.plr {
                    continue;
                }
                if !game.playeringame[i] {
                    continue;
                }
                let color = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { colors[i] };
                if let Some(mo) = p.mo {
                    let m = &game.mobjs[mo];
                    self.draw_line_character(screen, &PLAYER_ARROW, m.angle, color, m.x, m.y);
                }
            }
        }
        if self.cheating == 2 {
            for s in 0..game.level.numsectors {
                let mut t = game.level.sectors[s].thinglist;
                let mut guard = 0;
                while let Some(id) = t {
                    let m = &game.mobjs[id];
                    self.draw_line_character(screen, &THINTRIANGLE, m.angle, 112, m.x, m.y);
                    t = m.snext;
                    guard += 1;
                    if guard > 100000 {
                        break;
                    }
                }
            }
        }
        screen[(F_W * (F_H + 1) / 2) as usize] = 96;
        for i in 0..10 {
            let (mx, my) = self.markpoints[i];
            if mx != -1 {
                let fx = self.cxmtof(mx);
                let fy = self.cymtof(my);
                if fx >= 0 && fx <= F_W - 5 && fy >= 0 && fy <= F_H - 6 {
                    if let Some(l) = game.wad.check_num(&format!("AMMNUM{}", i)) {
                        video::draw_patch(screen, fx, fy, game.wad.lump(l), false);
                    }
                }
            }
        }
    }
}
