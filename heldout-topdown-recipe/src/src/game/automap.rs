//! Automap logic (chapter 10 §3). Drawing is in render/ui.rs.
use super::defs::*;
use super::fixed::*;
use super::input::*;
use super::Game;

pub const F_W: i32 = 320;
pub const F_H: i32 = 168;
const M_ZOOMIN: Fixed = 66846;
const M_ZOOMOUT: Fixed = 64250;
const F_PANINC: i32 = 4;

#[derive(Clone, Debug)]
pub struct Automap {
    pub active: bool,
    pub follow: bool,
    pub grid: bool,
    /// cheat state 0, 1, 2
    pub cheating: i32,
    pub bigstate: bool,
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
    pub min_scale_mtof: Fixed,
    pub max_scale_mtof: Fixed,
    pub mtof_zoommul: Fixed,
    pub ftom_zoommul: Fixed,
    pub pan_x: Fixed,
    pub pan_y: Fixed,
    pub oldloc: (Fixed, Fixed),
    pub marks: [Option<(Fixed, Fixed)>; 10],
    pub markpointnum: usize,
    pub lastlevel: i32,
    pub lastepisode: i32,
    /// the map was open and wasn't closed by am_stop (new or loaded game closed it)
    pub open_flag: bool,
}

impl Default for Automap {
    fn default() -> Self {
        Automap {
            active: false,
            follow: true,
            grid: false,
            cheating: 0,
            bigstate: false,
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
            scale_mtof: FRACUNIT,
            scale_ftom: FRACUNIT,
            min_scale_mtof: FRACUNIT,
            max_scale_mtof: 344064,
            mtof_zoommul: FRACUNIT,
            ftom_zoommul: FRACUNIT,
            pan_x: 0,
            pan_y: 0,
            oldloc: (MAXINT, 0),
            marks: [None; 10],
            markpointnum: 0,
            lastlevel: -1,
            lastepisode: -1,
            open_flag: false,
        }
    }
}

impl Automap {
    /// map units to frame pixels
    pub fn mtof(&self, x: Fixed) -> i32 {
        fixed_mul(x, self.scale_mtof) >> 16
    }
    pub fn ftom(&self, x: i32) -> Fixed {
        fixed_mul(x << 16, self.scale_ftom)
    }
    pub fn cxmtof(&self, x: Fixed) -> i32 {
        self.mtof(x.wrapping_sub(self.m_x))
    }
    pub fn cymtof(&self, y: Fixed) -> i32 {
        F_H - self.mtof(y.wrapping_sub(self.m_y))
    }
    fn activate_new_scale(&mut self) {
        self.m_x += self.m_w / 2;
        self.m_y += self.m_h / 2;
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
        self.m_x -= self.m_w / 2;
        self.m_y -= self.m_h / 2;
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
    fn change_window_loc(&mut self) {
        if self.pan_x != 0 || self.pan_y != 0 {
            self.follow = false;
            self.oldloc.0 = MAXINT;
        }
        self.m_x += self.pan_x;
        self.m_y += self.pan_y;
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
}

impl Game {
    /// The player the automap shows.
    pub fn am_player(&self) -> usize {
        if self.playeringame[self.consoleplayer] {
            return self.consoleplayer;
        }
        (0..MAXPLAYERS).find(|&i| self.playeringame[i]).unwrap_or(0)
    }

    fn am_player_pos(&self) -> Option<(Fixed, Fixed)> {
        let mo = self.players[self.am_player()].mo?;
        Some((self.mobjs[mo].x, self.mobjs[mo].y))
    }

    fn am_level_init_real(&mut self) {
        self.am.marks = [None; 10];
        self.am.markpointnum = 0;
        let mut min_x = MAXINT;
        let mut min_y = MAXINT;
        let mut max_x = -MAXINT;
        let mut max_y = -MAXINT;
        for v in &self.map.vertexes {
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
        am.min_scale_mtof = a.min(b);
        am.max_scale_mtof = 344064;
        am.scale_mtof = fixed_div(am.min_scale_mtof, 45875);
        if am.scale_mtof > am.max_scale_mtof {
            am.scale_mtof = am.min_scale_mtof;
        }
        am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
    }

    /// Opens the automap (chapter 10 §3.2).
    pub fn am_start(&mut self) {
        if self.am.open_flag {
            // a new or loaded game closed it: the cheats get their key now
            self.cheat_key(0);
        }
        if self.am.lastlevel != self.gamemap || self.am.lastepisode != self.gameepisode {
            self.am_level_init_real();
            self.am.lastlevel = self.gamemap;
            self.am.lastepisode = self.gameepisode;
        }
        let am = &mut self.am;
        am.active = true;
        am.open_flag = true;
        am.oldloc.0 = MAXINT;
        am.pan_x = 0;
        am.pan_y = 0;
        am.ftom_zoommul = FRACUNIT;
        am.mtof_zoommul = FRACUNIT;
        am.m_w = am.ftom(F_W);
        am.m_h = am.ftom(F_H);
        if let Some((x, y)) = self.am_player_pos() {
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
    }

    pub fn am_stop(&mut self) {
        self.am.active = false;
        self.am.open_flag = false;
        self.cheat_key(0);
    }

    /// Called at every level setup. Zoom and marks stay while map and episode are the same.
    pub fn am_level_init(&mut self) {}

    /// Chapter 10 §3.4.
    pub fn am_ticker(&mut self) {
        if !self.am.active {
            return;
        }
        if self.am.follow {
            if let Some((x, y)) = self.am_player_pos() {
                if self.am.oldloc != (x, y) {
                    let am = &mut self.am;
                    am.m_x = am.ftom(am.mtof(x)) - am.m_w / 2;
                    am.m_y = am.ftom(am.mtof(y)) - am.m_h / 2;
                    am.oldloc = (x, y);
                }
            }
        }
        if self.am.ftom_zoommul != FRACUNIT {
            self.am.change_window_scale();
        }
        if self.am.pan_x != 0 || self.am.pan_y != 0 {
            self.am.change_window_loc();
        }
    }

    /// Keys of chapter 10 §3.2, §3.3. Returns true if used up.
    pub fn am_responder(&mut self, ev: super::Event) -> bool {
        if !self.am.active {
            if ev == super::Event::KeyDown(SC_TAB) {
                self.am_start();
                return true;
            }
            return false;
        }
        let cp = self.consoleplayer;
        match ev {
            super::Event::KeyDown(key) => {
                let mut rc = true;
                match key {
                    SC_RIGHT if !self.am.follow => self.am.pan_x = self.am.ftom(F_PANINC),
                    SC_LEFT if !self.am.follow => self.am.pan_x = -self.am.ftom(F_PANINC),
                    SC_UP if !self.am.follow => self.am.pan_y = self.am.ftom(F_PANINC),
                    SC_DOWN if !self.am.follow => self.am.pan_y = -self.am.ftom(F_PANINC),
                    SC_MINUS => {
                        self.am.mtof_zoommul = M_ZOOMOUT;
                        self.am.ftom_zoommul = M_ZOOMIN;
                    }
                    SC_EQUALS => {
                        self.am.mtof_zoommul = M_ZOOMIN;
                        self.am.ftom_zoommul = M_ZOOMOUT;
                    }
                    SC_TAB => {
                        self.am.bigstate = false;
                        self.am.active = false;
                        self.am.open_flag = false;
                        // the closing Tab is compared with iddt below; then the cheats get key 0
                    }
                    11 => {
                        // '0': overview
                        let am = &mut self.am;
                        am.bigstate = !am.bigstate;
                        if am.bigstate {
                            am.old_m_x = am.m_x;
                            am.old_m_y = am.m_y;
                            am.old_m_w = am.m_w;
                            am.old_m_h = am.m_h;
                            am.min_out_window_scale();
                        } else {
                            am.m_w = am.old_m_w;
                            am.m_h = am.old_m_h;
                            if !am.follow {
                                am.m_x = am.old_m_x;
                                am.m_y = am.old_m_y;
                            } else if let Some((x, y)) = self.am_player_pos() {
                                let am = &mut self.am;
                                am.m_x = x - am.m_w / 2;
                                am.m_y = y - am.m_h / 2;
                            }
                            let am = &mut self.am;
                            am.scale_mtof = fixed_div(F_W << FRACBITS, am.m_w);
                            am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
                        }
                    }
                    33 => {
                        // 'f'
                        self.am.follow = !self.am.follow;
                        self.am.oldloc.0 = MAXINT;
                        let m = if self.am.follow { "AMSTR_FOLLOWON" } else { "AMSTR_FOLLOWOFF" };
                        self.players[cp].message = Some(self.text(m));
                    }
                    34 => {
                        // 'g'
                        self.am.grid = !self.am.grid;
                        let m = if self.am.grid { "AMSTR_GRIDON" } else { "AMSTR_GRIDOFF" };
                        self.players[cp].message = Some(self.text(m));
                    }
                    50 => {
                        // 'm'
                        let n = self.am.markpointnum;
                        self.players[cp].message = Some(format!("{} {}", self.text("AMSTR_MARKEDSPOT"), n));
                        let am = &mut self.am;
                        am.marks[n] = Some((am.m_x + am.m_w / 2, am.m_y + am.m_h / 2));
                        am.markpointnum = (n + 1) % 10;
                    }
                    46 => {
                        // 'c'
                        self.am.marks = [None; 10];
                        self.am.markpointnum = 0;
                        self.players[cp].message = Some(self.text("AMSTR_MARKSCLEARED"));
                    }
                    _ => rc = false,
                }
                if self.deathmatch == 0 {
                    let c = scancode_char(key).unwrap_or(0xff);
                    if super::cheats::check_cheat(&self.cheat_codes.amap, &mut self.cheat_state.amap, c) {
                        rc = false;
                        self.am.cheating = (self.am.cheating + 1) % 3;
                    }
                }
                if key == SC_TAB {
                    self.cheat_key(0);
                }
                rc
            }
            super::Event::KeyUp(key) => {
                match key {
                    SC_RIGHT | SC_LEFT if !self.am.follow => self.am.pan_x = 0,
                    SC_UP | SC_DOWN if !self.am.follow => self.am.pan_y = 0,
                    SC_MINUS | SC_EQUALS => {
                        self.am.mtof_zoommul = FRACUNIT;
                        self.am.ftom_zoommul = FRACUNIT;
                    }
                    _ => {}
                }
                false
            }
            _ => false,
        }
    }
}
