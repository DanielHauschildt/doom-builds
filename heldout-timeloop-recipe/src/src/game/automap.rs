//! Automap logic (chapter 10 §3): opening, keys, scale and window. Drawing is in `crate::screen`.
use super::input::*;
use super::*;

pub const F_W: i32 = 320;
pub const F_H: i32 = 168;
const M_ZOOMIN: i32 = 66846;
const M_ZOOMOUT: i32 = 64250;

#[derive(Clone)]
pub struct Automap {
    pub stopped: bool,
    pub lastlevel: i32,
    pub lastepisode: i32,
    pub followplayer: bool,
    pub grid: bool,
    /// 0 normal, 1 all lines, 2 lines and things
    pub cheating: i32,
    pub bigstate: bool,
    /// progress of iddt
    pub cheat_pos: usize,
    pub m_x: Fixed,
    pub m_y: Fixed,
    pub m_w: Fixed,
    pub m_h: Fixed,
    pub m_x2: Fixed,
    pub m_y2: Fixed,
    pub old_m_x: Fixed,
    pub old_m_y: Fixed,
    pub old_m_w: Fixed,
    pub old_m_h: Fixed,
    pub min_x: Fixed,
    pub min_y: Fixed,
    pub max_x: Fixed,
    pub max_y: Fixed,
    pub min_scale_mtof: Fixed,
    pub max_scale_mtof: Fixed,
    pub scale_mtof: Fixed,
    pub scale_ftom: Fixed,
    pub mtof_zoommul: Fixed,
    pub ftom_zoommul: Fixed,
    pub paninc_x: Fixed,
    pub paninc_y: Fixed,
    pub oldloc_x: Fixed,
    pub oldloc_y: Fixed,
    /// player shown
    pub plr: usize,
    pub markpoints: [(Fixed, Fixed); 10],
    pub markpointnum: usize,
}

impl Default for Automap {
    fn default() -> Self {
        Automap {
            stopped: true,
            lastlevel: -1,
            lastepisode: -1,
            followplayer: true,
            grid: false,
            cheating: 0,
            bigstate: false,
            cheat_pos: 0,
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
            scale_mtof: 0x3333,
            scale_ftom: 0,
            mtof_zoommul: FRACUNIT,
            ftom_zoommul: FRACUNIT,
            paninc_x: 0,
            paninc_y: 0,
            oldloc_x: i32::MAX,
            oldloc_y: 0,
            plr: 0,
            markpoints: [(-1, -1); 10],
            markpointnum: 0,
        }
    }
}

impl Automap {
    /// units -> pixels
    pub fn mtof(&self, x: Fixed) -> i32 {
        fixed_mul(x, self.scale_mtof) >> 16
    }
    /// pixels -> units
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
        self.m_x2 = self.m_x + self.m_w;
        self.m_y2 = self.m_y + self.m_h;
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
        if self.paninc_x != 0 || self.paninc_y != 0 {
            self.followplayer = false;
            self.oldloc_x = i32::MAX;
        }
        self.m_x += self.paninc_x;
        self.m_y += self.paninc_y;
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
    fn clear_marks(&mut self) {
        self.markpoints = [(-1, -1); 10];
        self.markpointnum = 0;
    }
}

impl Game {
    fn am_level_init(&mut self) {
        self.am.clear_marks();
        let (mut minx, mut miny, mut maxx, mut maxy) = (i32::MAX, i32::MAX, -i32::MAX, -i32::MAX);
        for &(x, y) in &self.lev.vertexes {
            if x < minx {
                minx = x;
            } else if x > maxx {
                maxx = x;
            }
            if y < miny {
                miny = y;
            } else if y > maxy {
                maxy = y;
            }
        }
        let am = &mut self.am;
        am.min_x = minx;
        am.min_y = miny;
        am.max_x = maxx;
        am.max_y = maxy;
        let max_w = maxx.wrapping_sub(minx);
        let max_h = maxy.wrapping_sub(miny);
        let a = fixed_div(F_W << FRACBITS, max_w);
        let b = fixed_div(F_H << FRACBITS, max_h);
        am.min_scale_mtof = if a < b { a } else { b };
        am.max_scale_mtof = fixed_div(F_H << FRACBITS, 2 * 16 * FRACUNIT);
        am.scale_mtof = fixed_div(am.min_scale_mtof, 45875);
        if am.scale_mtof > am.max_scale_mtof {
            am.scale_mtof = am.min_scale_mtof;
        }
        am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
    }

    fn am_player_pos(&self) -> (Fixed, Fixed, Angle) {
        match self.players[self.am.plr].mo {
            Some(m) => (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].angle),
            None => (0, 0, 0),
        }
    }

    fn am_start(&mut self) {
        if !self.am.stopped {
            self.am_stop();
        }
        self.am.stopped = false;
        if self.am.lastlevel != self.gamemap || self.am.lastepisode != self.gameepisode {
            self.am_level_init();
            self.am.lastlevel = self.gamemap;
            self.am.lastepisode = self.gameepisode;
        }
        // init variables
        self.automapactive = true;
        self.am.oldloc_x = i32::MAX;
        self.am.paninc_x = 0;
        self.am.paninc_y = 0;
        self.am.ftom_zoommul = FRACUNIT;
        self.am.mtof_zoommul = FRACUNIT;
        self.am.m_w = self.am.ftom(F_W);
        self.am.m_h = self.am.ftom(F_H);
        let mut pnum = self.consoleplayer;
        if !self.playeringame[pnum] {
            pnum = (0..4).find(|&i| self.playeringame[i]).unwrap_or(0);
        }
        self.am.plr = pnum;
        let (px, py, _) = self.am_player_pos();
        self.am.m_x = px - self.am.m_w / 2;
        self.am.m_y = py - self.am.m_h / 2;
        self.am.change_window_loc();
        self.am.old_m_x = self.am.m_x;
        self.am.old_m_y = self.am.m_y;
        self.am.old_m_w = self.am.m_w;
        self.am.old_m_h = self.am.m_h;
        // status bar: complete drawing
        self.st.firsttime = true;
    }

    /// Closes the automap (local player died, level completed, or Tab).
    pub fn am_stop(&mut self) {
        self.automapactive = false;
        self.am.stopped = true;
        // closing feeds the cheats a key with code 0 (§3.2)
        self.cheat_responder(input::Event::KeyDown(0));
    }

    /// Once per tic of a level (§3.4).
    pub fn am_ticker(&mut self) {
        if !self.automapactive {
            return;
        }
        if self.am.followplayer {
            let (px, py, _) = self.am_player_pos();
            if self.am.oldloc_x != px || self.am.oldloc_y != py {
                let am = &mut self.am;
                am.m_x = am.ftom(am.mtof(px)) - am.m_w / 2;
                am.m_y = am.ftom(am.mtof(py)) - am.m_h / 2;
                am.m_x2 = am.m_x + am.m_w;
                am.m_y2 = am.m_y + am.m_h;
                am.oldloc_x = px;
                am.oldloc_y = py;
            }
        }
        let am = &mut self.am;
        if am.ftom_zoommul != FRACUNIT {
            am.scale_mtof = fixed_mul(am.scale_mtof, am.mtof_zoommul);
            am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
            if am.scale_mtof < am.min_scale_mtof {
                am.min_out_window_scale();
            } else if am.scale_mtof > am.max_scale_mtof {
                am.max_out_window_scale();
            } else {
                am.activate_new_scale();
            }
        }
        if am.paninc_x != 0 || am.paninc_y != 0 {
            am.change_window_loc();
        }
    }

    /// The iddt cheat (§3.3, chapter 01 §9.1). True when complete.
    fn am_check_cheat(&mut self, key: i32) -> bool {
        let seq = self.info.cheat("Map cheat").to_vec();
        if seq.is_empty() {
            return false;
        }
        let k = if (b'A' as i32..=b'Z' as i32).contains(&key) { key + 32 } else { key };
        if self.am.cheat_pos < seq.len() && k == seq[self.am.cheat_pos] as i32 {
            self.am.cheat_pos += 1;
        } else {
            self.am.cheat_pos = 0;
        }
        if self.am.cheat_pos >= seq.len() {
            self.am.cheat_pos = 0;
            return true;
        }
        false
    }

    /// Automap keys (chapter 10 §3.3).
    pub fn am_responder(&mut self, ev: input::Event) -> bool {
        let mut rc = false;
        let cp = self.consoleplayer;
        if !self.automapactive {
            if let Event::KeyDown(KEY_TAB) = ev {
                self.am_start();
                self.viewactive = false;
                rc = true;
            }
        } else if let Event::KeyDown(k) = ev {
            rc = true;
            let pan = self.am.ftom(4);
            match k {
                KEY_RIGHTARROW | KEY_LEFTARROW | KEY_UPARROW | KEY_DOWNARROW => {
                    if !self.am.followplayer {
                        match k {
                            KEY_RIGHTARROW => self.am.paninc_x = pan,
                            KEY_LEFTARROW => self.am.paninc_x = -pan,
                            KEY_UPARROW => self.am.paninc_y = pan,
                            _ => self.am.paninc_y = -pan,
                        }
                    } else {
                        rc = false;
                    }
                }
                KEY_MINUS => {
                    self.am.mtof_zoommul = M_ZOOMOUT;
                    self.am.ftom_zoommul = M_ZOOMIN;
                }
                KEY_EQUALS => {
                    self.am.mtof_zoommul = M_ZOOMIN;
                    self.am.ftom_zoommul = M_ZOOMOUT;
                }
                KEY_TAB => {
                    self.am.bigstate = false;
                    self.viewactive = true;
                    self.am_stop();
                }
                0x30 => {
                    self.am.bigstate = !self.am.bigstate;
                    let am = &mut self.am;
                    if am.bigstate {
                        am.old_m_x = am.m_x;
                        am.old_m_y = am.m_y;
                        am.old_m_w = am.m_w;
                        am.old_m_h = am.m_h;
                        am.min_out_window_scale();
                    } else {
                        let (px, py, _) = self.am_player_pos();
                        let am = &mut self.am;
                        am.m_w = am.old_m_w;
                        am.m_h = am.old_m_h;
                        if !am.followplayer {
                            am.m_x = am.old_m_x;
                            am.m_y = am.old_m_y;
                        } else {
                            am.m_x = px - am.m_w / 2;
                            am.m_y = py - am.m_h / 2;
                        }
                        am.m_x2 = am.m_x + am.m_w;
                        am.m_y2 = am.m_y + am.m_h;
                        am.scale_mtof = fixed_div(F_W << FRACBITS, am.m_w);
                        am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
                    }
                }
                0x66 => {
                    self.am.followplayer = !self.am.followplayer;
                    self.am.oldloc_x = i32::MAX;
                    let t = if self.am.followplayer { "follow mode on" } else { "follow mode off" };
                    self.players[cp].message = Some(self.info.text(t).to_string());
                }
                0x67 => {
                    self.am.grid = !self.am.grid;
                    let t = if self.am.grid { "grid on" } else { "grid off" };
                    self.players[cp].message = Some(self.info.text(t).to_string());
                }
                0x6d => {
                    let m = format!("{} {}", self.info.text("marked spot"), self.am.markpointnum);
                    self.players[cp].message = Some(m);
                    let am = &mut self.am;
                    am.markpoints[am.markpointnum] = (am.m_x + am.m_w / 2, am.m_y + am.m_h / 2);
                    am.markpointnum = (am.markpointnum + 1) % 10;
                }
                0x63 => {
                    self.am.clear_marks();
                    self.players[cp].message = Some(self.info.text("marks cleared").to_string());
                }
                _ => rc = false,
            }
            if self.deathmatch == 0 && self.am_check_cheat(k) {
                rc = false;
                self.am.cheating = (self.am.cheating + 1) % 3;
            }
        } else if let Event::KeyUp(k) = ev {
            rc = false;
            match k {
                KEY_RIGHTARROW | KEY_LEFTARROW => {
                    if !self.am.followplayer {
                        self.am.paninc_x = 0;
                    }
                }
                KEY_UPARROW | KEY_DOWNARROW => {
                    if !self.am.followplayer {
                        self.am.paninc_y = 0;
                    }
                }
                KEY_MINUS | KEY_EQUALS => {
                    self.am.mtof_zoommul = FRACUNIT;
                    self.am.ftom_zoommul = FRACUNIT;
                }
                _ => {}
            }
        }
        rc
    }
}
