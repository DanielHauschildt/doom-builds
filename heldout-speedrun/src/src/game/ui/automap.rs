//! Automap state and keys (chapter 10 §3). Drawing is in `crate::draw::ui::automap`.
use crate::game::event::*;
use crate::game::fixed::*;
use crate::game::Game;

pub const F_W: i32 = 320;
pub const F_H: i32 = 168;
pub const M_ZOOMIN: i32 = 66846;
pub const M_ZOOMOUT: i32 = 64250;
const PLAYERRADIUS: i32 = 16 * FRACUNIT;

#[derive(Clone)]
pub struct Automap {
    pub active: bool,
    pub cheating: i32,
    pub grid: bool,
    pub followplayer: bool,
    pub bigstate: bool,
    pub lastlevel: i32,
    pub lastepisode: i32,
    pub scale_mtof: Fixed,
    pub scale_ftom: Fixed,
    pub min_scale_mtof: Fixed,
    pub max_scale_mtof: Fixed,
    pub m_x: Fixed,
    pub m_y: Fixed,
    pub m_w: Fixed,
    pub m_h: Fixed,
    pub m_x2: Fixed,
    pub m_y2: Fixed,
    pub min_x: Fixed,
    pub min_y: Fixed,
    pub max_x: Fixed,
    pub max_y: Fixed,
    pub old_m_x: Fixed,
    pub old_m_y: Fixed,
    pub old_m_w: Fixed,
    pub old_m_h: Fixed,
    pub f_oldloc: (Fixed, Fixed),
    pub paninc: (Fixed, Fixed),
    pub mtof_zoommul: Fixed,
    pub ftom_zoommul: Fixed,
    pub markpoints: [(Fixed, Fixed); 10],
    pub markpointnum: usize,
    /// player whose arrow is shown and on whom the window centers
    pub plr: usize,
    pub cheat_pos: usize,
    /// a new or loaded game closed the map: feed the cheats at next open
    pub pending_feed: bool,
}

impl Default for Automap {
    fn default() -> Self {
        Automap {
            active: false,
            cheating: 0,
            grid: false,
            followplayer: true,
            bigstate: false,
            lastlevel: -1,
            lastepisode: -1,
            scale_mtof: 0x10000,
            scale_ftom: 0x10000,
            min_scale_mtof: 0,
            max_scale_mtof: 0,
            m_x: 0,
            m_y: 0,
            m_w: 0,
            m_h: 0,
            m_x2: 0,
            m_y2: 0,
            min_x: 0,
            min_y: 0,
            max_x: 0,
            max_y: 0,
            old_m_x: 0,
            old_m_y: 0,
            old_m_w: 0,
            old_m_h: 0,
            f_oldloc: (MAXINT, 0),
            paninc: (0, 0),
            mtof_zoommul: FRACUNIT,
            ftom_zoommul: FRACUNIT,
            markpoints: [(-1, -1); 10],
            markpointnum: 0,
            plr: 0,
            cheat_pos: 0,
            pending_feed: false,
        }
    }
}

impl Automap {
    #[inline]
    pub fn ftom(&self, x: i32) -> Fixed {
        fixed_mul(x << 16, self.scale_ftom)
    }
    #[inline]
    pub fn mtof(&self, x: Fixed) -> i32 {
        fixed_mul(x, self.scale_mtof) >> 16
    }
    pub fn cxmtof(&self, x: Fixed) -> i32 {
        self.mtof(x.wrapping_sub(self.m_x))
    }
    pub fn cymtof(&self, y: Fixed) -> i32 {
        F_H - self.mtof(y.wrapping_sub(self.m_y))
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
    fn min_out(&mut self) {
        self.scale_mtof = self.min_scale_mtof;
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }
    fn max_out(&mut self) {
        self.scale_mtof = self.max_scale_mtof;
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }
    fn change_window_loc(&mut self) {
        if self.paninc.0 != 0 || self.paninc.1 != 0 {
            self.followplayer = false;
            self.f_oldloc.0 = MAXINT;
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
}

impl Game {
    fn am_find_min_max(&mut self) {
        let mut min_x = MAXINT;
        let mut min_y = MAXINT;
        let mut max_x = -MAXINT;
        let mut max_y = -MAXINT;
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
        let am = &mut self.ui.am;
        am.min_x = min_x;
        am.min_y = min_y;
        am.max_x = max_x;
        am.max_y = max_y;
        let max_w = max_x.wrapping_sub(min_x);
        let max_h = max_y.wrapping_sub(min_y);
        let a = fixed_div(F_W << 16, max_w);
        let b = fixed_div(F_H << 16, max_h);
        am.min_scale_mtof = if a < b { a } else { b };
        am.max_scale_mtof = fixed_div(F_H << 16, 2 * PLAYERRADIUS);
    }

    fn am_level_init(&mut self) {
        self.ui.am.markpoints = [(-1, -1); 10];
        self.ui.am.markpointnum = 0;
        self.am_find_min_max();
        let am = &mut self.ui.am;
        am.scale_mtof = fixed_div(am.min_scale_mtof, 45875);
        if am.scale_mtof > am.max_scale_mtof {
            am.scale_mtof = am.min_scale_mtof;
        }
        am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
    }

    /// Opens the map (chapter 10 §3.2).
    pub fn am_start(&mut self) {
        if self.ui.am.pending_feed {
            self.ui.am.pending_feed = false;
            self.cheat_feed(0);
        }
        if self.ui.am.lastlevel != self.gamemap || self.ui.am.lastepisode != self.gameepisode {
            self.am_level_init();
            self.ui.am.lastlevel = self.gamemap;
            self.ui.am.lastepisode = self.gameepisode;
        }
        let mut pnum = self.consoleplayer;
        if !self.playeringame[pnum] {
            pnum = (0..4).find(|&i| self.playeringame[i]).unwrap_or(0);
        }
        let (px, py) = match self.players[pnum].mo {
            Some(m) => (self.mobjs[m].x, self.mobjs[m].y),
            None => (0, 0),
        };
        let am = &mut self.ui.am;
        am.active = true;
        am.f_oldloc.0 = MAXINT;
        am.paninc = (0, 0);
        am.ftom_zoommul = FRACUNIT;
        am.mtof_zoommul = FRACUNIT;
        am.m_w = am.ftom(F_W);
        am.m_h = am.ftom(F_H);
        am.plr = pnum;
        am.m_x = px.wrapping_sub(am.m_w / 2);
        am.m_y = py.wrapping_sub(am.m_h / 2);
        am.change_window_loc();
        am.old_m_x = am.m_x;
        am.old_m_y = am.m_y;
        am.old_m_w = am.m_w;
        am.old_m_h = am.m_h;
        self.ui.st.firsttime = true;
    }

    /// Closes the map (death, level completed, Tab). Feeds the cheats a key 0.
    pub fn am_stop(&mut self) {
        if self.ui.am.active {
            self.ui.am.active = false;
            self.cheat_feed(0);
        }
    }

    /// Closes the map because a new or loaded game starts: the cheats get
    /// their key 0 only the next time the map opens.
    pub fn am_stop_new_game(&mut self) {
        if self.ui.am.active {
            self.ui.am.active = false;
            self.ui.am.pending_feed = true;
        }
    }

    pub fn am_responder(&mut self, ev: &Event) -> bool {
        let mut rc = false;
        if !self.ui.am.active {
            if let Event::KeyDown(KEY_TAB) = ev {
                self.am_start();
                self.viewactive = false;
                rc = true;
            }
            return rc;
        }
        match *ev {
            Event::KeyDown(key) => {
                rc = true;
                let plr = self.ui.am.plr;
                let mut msg: Option<String> = None;
                {
                    let am = &mut self.ui.am;
                    match key {
                        KEY_RIGHTARROW => {
                            if !am.followplayer {
                                am.paninc.0 = am.ftom(4);
                            } else {
                                rc = false;
                            }
                        }
                        KEY_LEFTARROW => {
                            if !am.followplayer {
                                am.paninc.0 = -am.ftom(4);
                            } else {
                                rc = false;
                            }
                        }
                        KEY_UPARROW => {
                            if !am.followplayer {
                                am.paninc.1 = am.ftom(4);
                            } else {
                                rc = false;
                            }
                        }
                        KEY_DOWNARROW => {
                            if !am.followplayer {
                                am.paninc.1 = -am.ftom(4);
                            } else {
                                rc = false;
                            }
                        }
                        KEY_MINUS => {
                            am.mtof_zoommul = M_ZOOMOUT;
                            am.ftom_zoommul = M_ZOOMIN;
                        }
                        KEY_EQUALS => {
                            am.mtof_zoommul = M_ZOOMIN;
                            am.ftom_zoommul = M_ZOOMOUT;
                        }
                        KEY_TAB => {}
                        k if k == b'0' as i32 => {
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
                                if !am.followplayer {
                                    am.m_x = am.old_m_x;
                                    am.m_y = am.old_m_y;
                                } else {
                                    am.m_x = 0;
                                    am.m_y = 0; // fixed below
                                }
                            }
                        }
                        k if k == b'f' as i32 => {
                            am.followplayer = !am.followplayer;
                            am.f_oldloc.0 = MAXINT;
                            msg = Some(if am.followplayer { "follow mode on" } else { "follow mode off" }.to_string());
                        }
                        k if k == b'g' as i32 => {
                            am.grid = !am.grid;
                            msg = Some(if am.grid { "grid on" } else { "grid off" }.to_string());
                        }
                        k if k == b'm' as i32 => {
                            msg = Some(format!("\u{1}{}", am.markpointnum));
                            let n = am.markpointnum;
                            am.markpoints[n] = (am.m_x.wrapping_add(am.m_w / 2), am.m_y.wrapping_add(am.m_h / 2));
                            am.markpointnum = (n + 1) % 10;
                        }
                        k if k == b'c' as i32 => {
                            am.markpoints = [(-1, -1); 10];
                            am.markpointnum = 0;
                            msg = Some("marks cleared".to_string());
                        }
                        _ => rc = false,
                    }
                }
                if key == KEY_TAB {
                    self.ui.am.bigstate = false;
                    self.viewactive = true;
                    self.am_stop();
                }
                if key == b'0' as i32 && !self.ui.am.bigstate {
                    // restore: center on the player if following, then the scale
                    if self.ui.am.followplayer {
                        if let Some(m) = self.players[plr].mo {
                            let (x, y) = (self.mobjs[m].x, self.mobjs[m].y);
                            let am = &mut self.ui.am;
                            am.m_x = x.wrapping_sub(am.m_w / 2);
                            am.m_y = y.wrapping_sub(am.m_h / 2);
                        }
                    }
                    let am = &mut self.ui.am;
                    am.m_x2 = am.m_x.wrapping_add(am.m_w);
                    am.m_y2 = am.m_y.wrapping_add(am.m_h);
                    am.scale_mtof = fixed_div(F_W << 16, am.m_w);
                    am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
                }
                if let Some(m) = msg {
                    let text = if let Some(n) = m.strip_prefix('\u{1}') {
                        format!("{} {}", self.text("marked spot"), n)
                    } else {
                        self.text(&m)
                    };
                    self.players[plr].message = Some(text);
                }
                // the map cheat, also for the Tab that closed the map
                if self.deathmatch == 0 && self.am_check_cheat(key) {
                    rc = false;
                    self.ui.am.cheating = (self.ui.am.cheating + 1) % 3;
                }
            }
            Event::KeyUp(key) => {
                rc = false;
                let am = &mut self.ui.am;
                match key {
                    KEY_RIGHTARROW | KEY_LEFTARROW => {
                        if !am.followplayer {
                            am.paninc.0 = 0;
                        }
                    }
                    KEY_UPARROW | KEY_DOWNARROW => {
                        if !am.followplayer {
                            am.paninc.1 = 0;
                        }
                    }
                    KEY_MINUS | KEY_EQUALS => {
                        am.mtof_zoommul = FRACUNIT;
                        am.ftom_zoommul = FRACUNIT;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        rc
    }

    /// Progress of `iddt` by the cheat rule of chapter 01 §9.1.
    fn am_check_cheat(&mut self, key: i32) -> bool {
        let seq: Vec<u8> = self.info.cheat("Map cheat").to_vec();
        let am = &mut self.ui.am;
        if seq.is_empty() {
            return true;
        }
        if am.cheat_pos < seq.len() && key == seq[am.cheat_pos] as i32 {
            am.cheat_pos += 1;
        } else {
            am.cheat_pos = 0;
        }
        if am.cheat_pos >= seq.len() {
            am.cheat_pos = 0;
            return true;
        }
        false
    }

    pub fn am_ticker(&mut self) {
        if !self.ui.am.active {
            return;
        }
        if self.ui.am.followplayer {
            let plr = self.ui.am.plr;
            if let Some(m) = self.players[plr].mo {
                let (x, y) = (self.mobjs[m].x, self.mobjs[m].y);
                let am = &mut self.ui.am;
                if am.f_oldloc.0 != x || am.f_oldloc.1 != y {
                    am.m_x = am.ftom(am.mtof(x)).wrapping_sub(am.m_w / 2);
                    am.m_y = am.ftom(am.mtof(y)).wrapping_sub(am.m_h / 2);
                    am.m_x2 = am.m_x.wrapping_add(am.m_w);
                    am.m_y2 = am.m_y.wrapping_add(am.m_h);
                    am.f_oldloc = (x, y);
                }
            }
        }
        let am = &mut self.ui.am;
        if am.ftom_zoommul != FRACUNIT {
            am.scale_mtof = fixed_mul(am.scale_mtof, am.mtof_zoommul);
            am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
            if am.scale_mtof < am.min_scale_mtof {
                am.min_out();
            } else if am.scale_mtof > am.max_scale_mtof {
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
