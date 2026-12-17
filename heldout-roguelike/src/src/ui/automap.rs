//! The automap (chapter 10 §3).
use crate::fixed::*;
use crate::info::Version;
use crate::input::*;
use crate::play::world::*;
use crate::wad::Wad;

const F_W: i32 = 320;
const F_H: i32 = 168;
const F_PANINC: i32 = 4;
const M_ZOOMIN: Fixed = 66846;
const M_ZOOMOUT: Fixed = 64250;
const MAX_SCALE: Fixed = 344064;
const MAPBLOCKUNITS: Fixed = 128 * FRACUNIT;

const BACKGROUND: u8 = 0;
const GRIDCOLOR: u8 = 104;
const WALLCOLOR: u8 = 176;
const TELECOLOR: u8 = 184;
const FDWALLCOLOR: u8 = 64;
const CDWALLCOLOR: u8 = 231;
const TSWALLCOLOR: u8 = 96;
const MAPPOWERCOLOR: u8 = 99;
const PLAYERCOLOR: u8 = 209;
const THINGCOLOR: u8 = 112;
const XHAIRCOLOR: u8 = 96;
const THEIR_COLORS: [u8; 4] = [112, 96, 64, 176];
const INVISCOLOR: u8 = 246;

type MLine = ((Fixed, Fixed), (Fixed, Fixed));

const PLAYER_ARROW: [MLine; 7] = [
    ((-1048576, 0), (1198372, 0)),
    ((1198372, 0), (599186, 299593)),
    ((1198372, 0), (599186, -299593)),
    ((-1048576, 0), (-1348168, 299593)),
    ((-1048576, 0), (-1348168, -299593)),
    ((-748983, 0), (-1048576, 299593)),
    ((-748983, 0), (-1048576, -299593)),
];

const CHEAT_PLAYER_ARROW: [MLine; 16] = [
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

/// What the automap did with an event.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AmResponse {
    /// Not used: pass the event on.
    NotEaten,
    /// Used up.
    Eaten,
    /// The map opened (event used up). The status bar must be drawn completely in the next
    /// picture. If `feed_cheat_zero`, the cheats of chapter 01 must get a key with code 0 now
    /// (a new or loaded game had closed the map, §3.2).
    Opened { feed_cheat_zero: bool },
    /// The map closed with Tab (event used up): feed the cheats a key with code 0 (§3.2).
    Closed,
}

pub struct Automap {
    active: bool,
    /// AM_Stop has run since the last opening (false: a new/loaded game closed the map)
    stopped: bool,
    lastlevel: i32,
    lastepisode: i32,
    // window, in map units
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
    scale_mtof: Fixed,
    scale_ftom: Fixed,
    min_scale_mtof: Fixed,
    max_scale_mtof: Fixed,
    paninc: (Fixed, Fixed),
    mtof_zoommul: Fixed,
    ftom_zoommul: Fixed,
    f_oldloc: (Fixed, Fixed),
    marks: [(Fixed, Fixed); 10],
    markpointnum: usize,
    pub followplayer: bool,
    pub grid: bool,
    /// cheat state 0, 1, 2
    pub cheating: i32,
    bigstate: bool,
    cheat_progress: usize,
    /// player shown
    pnum: usize,
    /// a recording started from the command line (`-playdemo`): all arrows in deathmatch
    pub singledemo: bool,
}

impl Default for Automap {
    fn default() -> Self {
        Automap::new()
    }
}

impl Automap {
    pub fn new() -> Automap {
        Automap {
            active: false,
            stopped: true,
            lastlevel: -1,
            lastepisode: -1,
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
            scale_mtof: 0,
            scale_ftom: 0,
            min_scale_mtof: 0,
            max_scale_mtof: MAX_SCALE,
            paninc: (0, 0),
            mtof_zoommul: FRACUNIT,
            ftom_zoommul: FRACUNIT,
            f_oldloc: (i32::MAX, 0),
            marks: [(-1, -1); 10],
            markpointnum: 0,
            followplayer: true,
            grid: false,
            cheating: 0,
            bigstate: false,
            cheat_progress: 0,
            pnum: 0,
            singledemo: false,
        }
    }

    pub fn is_open(&self) -> bool {
        self.active
    }

    #[inline]
    fn ftom(&self, x: i32) -> Fixed {
        fixed_mul(x << FRACBITS, self.scale_ftom)
    }
    #[inline]
    fn mtof(&self, x: Fixed) -> i32 {
        fixed_mul(x, self.scale_mtof) >> FRACBITS
    }
    #[inline]
    fn cxmtof(&self, x: Fixed) -> i32 {
        self.mtof(x.wrapping_sub(self.m_x))
    }
    #[inline]
    fn cymtof(&self, y: Fixed) -> i32 {
        F_H - self.mtof(y.wrapping_sub(self.m_y))
    }

    fn clear_marks(&mut self) {
        self.marks = [(-1, -1); 10];
        self.markpointnum = 0;
    }

    fn level_init(&mut self, world: &World) {
        self.clear_marks();
        // limits of the level
        let mut min_x = i32::MAX;
        let mut min_y = i32::MAX;
        let mut max_x = -i32::MAX;
        let mut max_y = -i32::MAX;
        for v in &world.level.vertexes {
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
        self.min_x = min_x;
        self.min_y = min_y;
        self.max_x = max_x;
        self.max_y = max_y;
        let max_w = max_x.wrapping_sub(min_x);
        let max_h = max_y.wrapping_sub(min_y);
        let a = fixed_div(F_W << FRACBITS, max_w);
        let b = fixed_div(F_H << FRACBITS, max_h);
        self.min_scale_mtof = if a < b { a } else { b };
        self.max_scale_mtof = MAX_SCALE;
        self.scale_mtof = fixed_div(self.min_scale_mtof, 45875);
        if self.scale_mtof > self.max_scale_mtof {
            self.scale_mtof = self.min_scale_mtof;
        }
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
    }

    fn shown_player(world: &World) -> usize {
        if world.playeringame[world.consoleplayer] {
            return world.consoleplayer;
        }
        (0..MAXPLAYERS).find(|&i| world.playeringame[i]).unwrap_or(world.consoleplayer)
    }

    fn player_pos(&self, world: &World) -> Option<(Fixed, Fixed, Angle)> {
        let mo = world.players[self.pnum].mo?;
        let m = world.mo(mo);
        Some((m.x, m.y, m.angle))
    }

    fn change_window_loc(&mut self) {
        if self.paninc.0 != 0 || self.paninc.1 != 0 {
            self.followplayer = false;
            self.f_oldloc.0 = i32::MAX;
        }
        self.m_x = self.m_x.wrapping_add(self.paninc.0);
        self.m_y = self.m_y.wrapping_add(self.paninc.1);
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
        self.m_x2 = self.m_x.wrapping_add(self.m_w);
        self.m_y2 = self.m_y.wrapping_add(self.m_h);
    }

    /// Opens the map (§3.2). Returns whether the cheats must get a key 0 now.
    fn start(&mut self, world: &World) -> bool {
        let feed = !self.stopped;
        self.stopped = false;
        if self.lastlevel != world.gamemap || self.lastepisode != world.gameepisode {
            self.level_init(world);
            self.lastlevel = world.gamemap;
            self.lastepisode = world.gameepisode;
        }
        self.active = true;
        self.f_oldloc.0 = i32::MAX;
        self.paninc = (0, 0);
        self.ftom_zoommul = FRACUNIT;
        self.mtof_zoommul = FRACUNIT;
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
        self.pnum = Self::shown_player(world);
        if let Some((x, y, _)) = self.player_pos(world) {
            self.m_x = x.wrapping_sub(self.m_w / 2);
            self.m_y = y.wrapping_sub(self.m_h / 2);
        }
        self.change_window_loc();
        self.old_m_x = self.m_x;
        self.old_m_y = self.m_y;
        self.old_m_w = self.m_w;
        self.old_m_h = self.m_h;
        feed
    }

    fn stop(&mut self) {
        self.active = false;
        self.stopped = true;
    }

    /// Closes the map without Tab: the local player died, the level was completed, or
    /// `World::autmap_close_request`. Returns true if it was open; then the cheats of chapter 01
    /// must get a key with code 0 (§3.2). "Overview" is kept.
    pub fn close(&mut self) -> bool {
        if !self.active {
            return false;
        }
        self.stop();
        true
    }

    /// A new or loaded game closes the map (§3.2): no cheat key now, but the next opening feeds one.
    pub fn close_by_new_game(&mut self) {
        self.active = false;
    }

    fn activate_new_scale(&mut self) {
        self.m_x = self.m_x.wrapping_add(self.m_w / 2);
        self.m_y = self.m_y.wrapping_add(self.m_h / 2);
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
        self.m_x = self.m_x.wrapping_sub(self.m_w / 2);
        self.m_y = self.m_y.wrapping_sub(self.m_h / 2);
        self.m_x2 = self.m_x.wrapping_add(self.m_w);
        self.m_y2 = self.m_y.wrapping_add(self.m_h);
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
    fn change_window_scale(&mut self) {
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
    fn save_scale_and_loc(&mut self) {
        self.old_m_x = self.m_x;
        self.old_m_y = self.m_y;
        self.old_m_w = self.m_w;
        self.old_m_h = self.m_h;
    }
    fn restore_scale_and_loc(&mut self, world: &World) {
        self.m_w = self.old_m_w;
        self.m_h = self.old_m_h;
        if !self.followplayer {
            self.m_x = self.old_m_x;
            self.m_y = self.old_m_y;
        } else if let Some((x, y, _)) = self.player_pos(world) {
            self.m_x = x.wrapping_sub(self.m_w / 2);
            self.m_y = y.wrapping_sub(self.m_h / 2);
        }
        self.m_x2 = self.m_x.wrapping_add(self.m_w);
        self.m_y2 = self.m_y.wrapping_add(self.m_h);
        self.scale_mtof = fixed_div(F_W << FRACBITS, self.m_w);
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
    }

    fn message(&self, world: &mut World, text: String) {
        world.players[self.pnum].message = Some(text);
    }

    /// The iddt cheat (chapter 01 §9.1 rule). Returns true when complete.
    fn check_cheat(&mut self, world: &World, key: i32) -> bool {
        let seq = &world.info.cheats[16];
        if seq.is_empty() {
            return false;
        }
        if self.cheat_progress < seq.len() && key == seq[self.cheat_progress] as i32 {
            self.cheat_progress += 1;
        } else {
            self.cheat_progress = 0;
        }
        if self.cheat_progress >= seq.len() {
            self.cheat_progress = 0;
            return true;
        }
        false
    }

    /// Chapter 10 §3.2/§3.3. Call in a level, after chat and cheats (chapter 01 §2.2).
    pub fn responder(&mut self, ev: &Event, world: &mut World) -> AmResponse {
        if !self.active {
            if let Event::KeyDown(KEY_TAB) = ev {
                let feed = self.start(world);
                return AmResponse::Opened { feed_cheat_zero: feed };
            }
            return AmResponse::NotEaten;
        }
        match *ev {
            Event::KeyDown(key) => {
                let mut rc = AmResponse::Eaten;
                match key {
                    KEY_RIGHTARROW | KEY_LEFTARROW | KEY_UPARROW | KEY_DOWNARROW => {
                        if !self.followplayer {
                            let d = self.ftom(F_PANINC);
                            match key {
                                KEY_RIGHTARROW => self.paninc.0 = d,
                                KEY_LEFTARROW => self.paninc.0 = -d,
                                KEY_UPARROW => self.paninc.1 = d,
                                _ => self.paninc.1 = -d,
                            }
                        } else {
                            rc = AmResponse::NotEaten;
                        }
                    }
                    KEY_MINUS => {
                        self.mtof_zoommul = M_ZOOMOUT;
                        self.ftom_zoommul = M_ZOOMIN;
                    }
                    KEY_EQUALS => {
                        self.mtof_zoommul = M_ZOOMIN;
                        self.ftom_zoommul = M_ZOOMOUT;
                    }
                    KEY_TAB => {
                        self.bigstate = false;
                        self.stop();
                        rc = AmResponse::Closed;
                    }
                    k if k == b'0' as i32 => {
                        self.bigstate = !self.bigstate;
                        if self.bigstate {
                            self.save_scale_and_loc();
                            self.min_out_window_scale();
                        } else {
                            self.restore_scale_and_loc(world);
                        }
                    }
                    k if k == b'f' as i32 => {
                        self.followplayer = !self.followplayer;
                        self.f_oldloc.0 = i32::MAX;
                        let t = if self.followplayer { "follow mode on" } else { "follow mode off" };
                        let t = world.info.text(t).to_string();
                        self.message(world, t);
                    }
                    k if k == b'g' as i32 => {
                        self.grid = !self.grid;
                        let t = if self.grid { "grid on" } else { "grid off" };
                        let t = world.info.text(t).to_string();
                        self.message(world, t);
                    }
                    k if k == b'm' as i32 => {
                        let t = format!("{} {}", world.info.text("marked spot"), self.markpointnum);
                        self.message(world, t);
                        self.marks[self.markpointnum] = (self.m_x.wrapping_add(self.m_w / 2), self.m_y.wrapping_add(self.m_h / 2));
                        self.markpointnum = (self.markpointnum + 1) % 10;
                    }
                    k if k == b'c' as i32 => {
                        self.clear_marks();
                        let t = world.info.text("marks cleared").to_string();
                        self.message(world, t);
                    }
                    _ => rc = AmResponse::NotEaten,
                }
                let cheat_ok = world.deathmatch == 0 || world.version <= Version::V18;
                if cheat_ok && self.check_cheat(world, key) {
                    if rc == AmResponse::Eaten {
                        rc = AmResponse::NotEaten;
                    }
                    self.cheating = (self.cheating + 1) % 3;
                }
                rc
            }
            Event::KeyUp(key) => {
                match key {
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
                    KEY_MINUS | KEY_EQUALS => {
                        self.mtof_zoommul = FRACUNIT;
                        self.ftom_zoommul = FRACUNIT;
                    }
                    _ => {}
                }
                AmResponse::NotEaten
            }
            _ => AmResponse::NotEaten,
        }
    }

    /// Once per tic of a level while the map is open, also when paused (§3.4).
    pub fn ticker(&mut self, world: &World) {
        if !self.active {
            return;
        }
        if self.followplayer {
            if let Some((x, y, _)) = self.player_pos(world) {
                if self.f_oldloc.0 != x || self.f_oldloc.1 != y {
                    self.m_x = self.ftom(self.mtof(x)).wrapping_sub(self.m_w / 2);
                    self.m_y = self.ftom(self.mtof(y)).wrapping_sub(self.m_h / 2);
                    self.m_x2 = self.m_x.wrapping_add(self.m_w);
                    self.m_y2 = self.m_y.wrapping_add(self.m_h);
                    self.f_oldloc = (x, y);
                }
            }
        }
        if self.ftom_zoommul != FRACUNIT {
            self.change_window_scale();
        }
        if self.paninc.0 != 0 || self.paninc.1 != 0 {
            self.change_window_loc();
        }
    }

    // ------------------------------------------------------------ drawing

    fn clip_mline(&self, ml: MLine) -> Option<((i32, i32), (i32, i32))> {
        const LEFT: i32 = 1;
        const RIGHT: i32 = 2;
        const BOTTOM: i32 = 4;
        const TOP: i32 = 8;
        let ((ax, ay), (bx, by)) = ml;
        let mut oc1 = if ay > self.m_y2 {
            TOP
        } else if ay < self.m_y {
            BOTTOM
        } else {
            0
        };
        let mut oc2 = if by > self.m_y2 {
            TOP
        } else if by < self.m_y {
            BOTTOM
        } else {
            0
        };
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
        let outcode = |x: i32, y: i32| -> i32 {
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
        };
        let mut a = (self.cxmtof(ax), self.cymtof(ay));
        let mut b = (self.cxmtof(bx), self.cymtof(by));
        oc1 = outcode(a.0, a.1);
        oc2 = outcode(b.0, b.1);
        if oc1 & oc2 != 0 {
            return None;
        }
        while oc1 | oc2 != 0 {
            let outside = if oc1 != 0 { oc1 } else { oc2 };
            let tmp;
            if outside & TOP != 0 {
                let dy = a.1.wrapping_sub(b.1);
                let dx = b.0.wrapping_sub(a.0);
                if dy == 0 {
                    return None;
                }
                tmp = (a.0.wrapping_add(dx.wrapping_mul(a.1) / dy), 0);
            } else if outside & BOTTOM != 0 {
                let dy = a.1.wrapping_sub(b.1);
                let dx = b.0.wrapping_sub(a.0);
                if dy == 0 {
                    return None;
                }
                tmp = (a.0.wrapping_add(dx.wrapping_mul(a.1 - F_H) / dy), F_H - 1);
            } else if outside & RIGHT != 0 {
                let dy = b.1.wrapping_sub(a.1);
                let dx = b.0.wrapping_sub(a.0);
                if dx == 0 {
                    return None;
                }
                tmp = (F_W - 1, a.1.wrapping_add(dy.wrapping_mul(F_W - 1 - a.0) / dx));
            } else {
                let dy = b.1.wrapping_sub(a.1);
                let dx = b.0.wrapping_sub(a.0);
                if dx == 0 {
                    return None;
                }
                tmp = (0, a.1.wrapping_add(dy.wrapping_mul(-a.0) / dx));
            }
            if outside == oc1 {
                a = tmp;
                oc1 = outcode(a.0, a.1);
            } else {
                b = tmp;
                oc2 = outcode(b.0, b.1);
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
        if ax > ay {
            let mut d = ay - ax / 2;
            loop {
                screen[(y * F_W + x) as usize] = color;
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
                screen[(y * F_W + x) as usize] = color;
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

    fn draw_mline(&self, screen: &mut [u8], ml: MLine, color: u8) {
        if let Some((a, b)) = self.clip_mline(ml) {
            Self::draw_fline(screen, a, b, color);
        }
    }

    fn draw_grid(&self, screen: &mut [u8], world: &World) {
        let mut start = self.m_x;
        let r = start.wrapping_sub(world.level.bmaporgx) % MAPBLOCKUNITS;
        if r != 0 {
            start = start.wrapping_add(MAPBLOCKUNITS - r);
        }
        let end = self.m_x.wrapping_add(self.m_w);
        let mut x = start;
        while x < end {
            self.draw_mline(screen, ((x, self.m_y), (x, self.m_y.wrapping_add(self.m_h))), GRIDCOLOR);
            x = x.wrapping_add(MAPBLOCKUNITS);
            if x < start {
                break;
            }
        }
        let mut start = self.m_y;
        let r = start.wrapping_sub(world.level.bmaporgy) % MAPBLOCKUNITS;
        if r != 0 {
            start = start.wrapping_add(MAPBLOCKUNITS - r);
        }
        let end = self.m_y.wrapping_add(self.m_h);
        let mut y = start;
        while y < end {
            self.draw_mline(screen, ((self.m_x, y), (self.m_x.wrapping_add(self.m_w), y)), GRIDCOLOR);
            y = y.wrapping_add(MAPBLOCKUNITS);
            if y < start {
                break;
            }
        }
    }

    fn draw_walls(&self, screen: &mut [u8], world: &World) {
        let allmap = world.players[self.pnum].powers[PW_ALLMAP] != 0;
        let secs = &world.level.sectors;
        for line in &world.level.lines {
            let l = ((line.v1.x, line.v1.y), (line.v2.x, line.v2.y));
            let color = if self.cheating == 0 && line.flags & crate::level::ML_DONTDRAW != 0 {
                continue;
            } else if self.cheating == 0 && line.flags & crate::level::ML_MAPPED == 0 {
                if allmap {
                    MAPPOWERCOLOR
                } else {
                    continue;
                }
            } else if let Some(back) = line.backsector {
                let front = &secs[line.frontsector];
                let back = &secs[back];
                if line.special == 39 {
                    TELECOLOR
                } else if line.flags & crate::level::ML_SECRET != 0 {
                    WALLCOLOR
                } else if back.floorheight != front.floorheight {
                    FDWALLCOLOR
                } else if back.ceilingheight != front.ceilingheight {
                    CDWALLCOLOR
                } else if self.cheating != 0 {
                    TSWALLCOLOR
                } else {
                    continue;
                }
            } else {
                WALLCOLOR
            };
            self.draw_mline(screen, l, color);
        }
    }

    fn draw_line_character(&self, screen: &mut [u8], shape: &[MLine], angle: Angle, color: u8, x: Fixed, y: Fixed) {
        let fa = fine(angle);
        let rot = |p: (Fixed, Fixed)| -> (Fixed, Fixed) {
            let (mut px, mut py) = p;
            if angle != 0 {
                let c = finecosine(fa);
                let s = finesine(fa);
                let nx = fixed_mul(px, c).wrapping_sub(fixed_mul(py, s));
                py = fixed_mul(px, s).wrapping_add(fixed_mul(py, c));
                px = nx;
            }
            (px.wrapping_add(x), py.wrapping_add(y))
        };
        for &(a, b) in shape {
            self.draw_mline(screen, (rot(a), rot(b)), color);
        }
    }

    fn draw_players(&self, screen: &mut [u8], world: &World) {
        if !world.netgame {
            if let Some((x, y, ang)) = self.player_pos(world) {
                if self.cheating != 0 {
                    self.draw_line_character(screen, &CHEAT_PLAYER_ARROW, ang, PLAYERCOLOR, x, y);
                } else {
                    self.draw_line_character(screen, &PLAYER_ARROW, ang, PLAYERCOLOR, x, y);
                }
            }
            return;
        }
        for i in 0..MAXPLAYERS {
            let p = &world.players[i];
            if world.deathmatch != 0 && !self.singledemo && i != self.pnum {
                continue;
            }
            if !world.playeringame[i] {
                continue;
            }
            let color = if p.powers[PW_INVISIBILITY] != 0 { INVISCOLOR } else { THEIR_COLORS[i] };
            if let Some(mo) = p.mo {
                let m = world.mo(mo);
                self.draw_line_character(screen, &PLAYER_ARROW, m.angle, color, m.x, m.y);
            }
        }
    }

    fn draw_things(&self, screen: &mut [u8], world: &World) {
        for sec in &world.level.sectors {
            let mut t = sec.thinglist;
            let mut guard = 0;
            while let Some(id) = t {
                let m = world.mo(id);
                self.draw_line_character(screen, &THING_TRIANGLE, m.angle, THINGCOLOR, m.x, m.y);
                t = m.snext;
                guard += 1;
                if guard > 1_000_000 {
                    break;
                }
            }
        }
    }

    fn draw_marks(&self, screen: &mut [u8], wad: &Wad) {
        for (i, &(mx, my)) in self.marks.iter().enumerate() {
            if mx == -1 {
                continue;
            }
            let fx = self.cxmtof(mx);
            let fy = self.cymtof(my);
            if fx >= 0 && fx <= F_W - 5 && fy >= 0 && fy <= F_H - 6 {
                super::draw_named(screen, wad, fx, fy, &format!("AMMNUM{}", i));
            }
        }
    }

    /// Draws the map into rows 0 to 167 (§3.5). Call only while open.
    pub fn drawer(&self, screen: &mut [u8], world: &World, wad: &Wad) {
        if !self.active {
            return;
        }
        screen[..(F_W * F_H) as usize].fill(BACKGROUND);
        if self.grid {
            self.draw_grid(screen, world);
        }
        self.draw_walls(screen, world);
        self.draw_players(screen, world);
        if self.cheating == 2 {
            self.draw_things(screen, world);
        }
        screen[(F_W * (F_H + 1) / 2) as usize] = XHAIRCOLOR;
        self.draw_marks(screen, wad);
    }
}

// ------------------------------------------------------------ test

/// Builds a world with a level and a player body at player start 1 (for tests).
pub fn test_world(t: &super::uitest::Ctx) -> World {
    use crate::level::{Level, MobjId};
    use crate::textures::Textures;
    let mut w = World::new(t.info.clone(), t.game.mode, t.game.version);
    let name = if t.game.commercial() { "MAP01" } else { "E1M1" };
    w.level = Level::load(&t.wad, &Textures::load(&t.wad), name);
    w.gameepisode = 1;
    w.gamemap = 1;
    w.playeringame[0] = true;
    let add = |w: &mut World, x: i32, y: i32, angle: Angle, ty: usize| -> MobjId {
        let id = w.mobjs.len() as MobjId;
        w.mobjs.push(Mobj { x: x << 16, y: y << 16, angle, ty, flags: MF_SOLID | MF_SHOOTABLE, ..Default::default() });
        w.set_thing_position(id);
        id
    };
    let things = w.level.things.clone();
    for th in &things {
        let angle = ((th.angle as i32 / 45) as u32).wrapping_mul(ANG45);
        if th.ty == 1 {
            let id = add(&mut w, th.x as i32, th.y as i32, angle, 0);
            w.mobjs[id as usize].player = Some(0);
            w.players[0].mo = Some(id);
            w.players[0].health = 100;
        } else if th.ty > 4 && th.ty != 11 {
            add(&mut w, th.x as i32, th.y as i32, angle, 1);
        }
    }
    w
}

pub fn uitest(t: &mut super::uitest::Ctx) {
    let mut w = test_world(t);
    let g = if t.game.commercial() { "d2" } else { "d1" };
    let (px, py) = {
        let m = w.mo(w.players[0].mo.unwrap());
        (m.x, m.y)
    };
    // lines near the start count as seen
    for l in w.level.lines.iter_mut() {
        let d = approx_distance(l.v1.x - px, l.v1.y - py);
        if d < 900 * FRACUNIT {
            l.flags |= crate::level::ML_MAPPED;
        }
    }
    let mut am = Automap::new();
    let r = am.responder(&Event::KeyDown(KEY_TAB), &mut w);
    assert_eq!(r, AmResponse::Opened { feed_cheat_zero: false });
    am.ticker(&w);
    t.clear(0);
    am.drawer(&mut t.video.screens[0], &w, &t.wad);
    t.save(&format!("{}_am_normal", g), 0);

    w.players[0].powers[PW_ALLMAP] = 1;
    am.drawer(&mut t.video.screens[0], &w, &t.wad);
    t.save(&format!("{}_am_allmap", g), 0);
    w.players[0].powers[PW_ALLMAP] = 0;

    for k in [b'g', b'm'] {
        am.responder(&Event::KeyDown(k as i32), &mut w);
    }
    // pan a bit right, then mark again
    am.responder(&Event::KeyDown(b'f' as i32), &mut w);
    am.responder(&Event::KeyDown(KEY_RIGHTARROW), &mut w);
    for _ in 0..20 {
        am.ticker(&w);
    }
    am.responder(&Event::KeyUp(KEY_RIGHTARROW), &mut w);
    am.responder(&Event::KeyDown(b'm' as i32), &mut w);
    am.ticker(&w);
    am.drawer(&mut t.video.screens[0], &w, &t.wad);
    t.save(&format!("{}_am_grid_marks", g), 0);
    println!("message: {:?}", w.players[0].message);

    for k in [b'i', b'd', b'd', b't'] {
        am.responder(&Event::KeyDown(k as i32), &mut w);
    }
    assert_eq!(am.cheating, 1);
    am.responder(&Event::KeyDown(b'f' as i32), &mut w);
    am.ticker(&w);
    am.drawer(&mut t.video.screens[0], &w, &t.wad);
    t.save(&format!("{}_am_iddt1", g), 0);
    for k in [b'i', b'd', b'd', b't'] {
        am.responder(&Event::KeyDown(k as i32), &mut w);
    }
    am.ticker(&w);
    am.drawer(&mut t.video.screens[0], &w, &t.wad);
    t.save(&format!("{}_am_iddt2", g), 0);

    am.responder(&Event::KeyDown(KEY_EQUALS), &mut w);
    for _ in 0..40 {
        am.ticker(&w);
    }
    am.responder(&Event::KeyUp(KEY_EQUALS), &mut w);
    am.drawer(&mut t.video.screens[0], &w, &t.wad);
    t.save(&format!("{}_am_zoomed", g), 0);

    am.responder(&Event::KeyDown(b'0' as i32), &mut w);
    am.drawer(&mut t.video.screens[0], &w, &t.wad);
    t.save(&format!("{}_am_overview", g), 0);
    am.responder(&Event::KeyDown(b'0' as i32), &mut w);
    let r = am.responder(&Event::KeyDown(KEY_TAB), &mut w);
    assert_eq!(r, AmResponse::Closed);
    assert!(!am.is_open());
}
