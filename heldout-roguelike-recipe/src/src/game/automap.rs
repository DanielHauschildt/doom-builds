//! Automap state and keys (chapter 10 §3). Drawing is in the draw module.
use super::input::*;

use super::*;

#[derive(Clone, Default)]
pub struct Automap {
    pub lastlevel: i32,
    pub lastepisode: i32,
    pub min_x: Fixed,
    pub min_y: Fixed,
    pub max_x: Fixed,
    pub max_y: Fixed,
    pub min_scale: Fixed,
    pub max_scale: Fixed,
    pub scale: Fixed,
    pub inv_scale: Fixed,
    pub m_x: Fixed,
    pub m_y: Fixed,
    pub m_w: Fixed,
    pub m_h: Fixed,
    pub old_x: Fixed,
    pub old_y: Fixed,
    pub old_w: Fixed,
    pub old_h: Fixed,
    pub pan_x: Fixed,
    pub pan_y: Fixed,
    pub zoom_mul: Fixed,
    pub follow: bool,
    pub follow_init: bool,
    pub grid: bool,
    pub cheating: i32,
    pub overview: bool,
    pub marks: [(Fixed, Fixed); 10],
    pub markpoints_used: [bool; 10],
    pub markpointnum: usize,
    pub f_oldloc: (Fixed, Fixed),
    pub cheat_pos: usize,
    pub stopped_by_game: bool,
    pub initialized: bool,
}

const F_W: i32 = 320;
const F_H: i32 = 168;

impl Game {
    fn am_ftom(&self, x: i32) -> Fixed {
        fixed_mul(x << 16, self.am.inv_scale)
    }
    pub fn am_mtof(&self, x: Fixed) -> i32 {
        fixed_mul(x, self.am.scale) >> 16
    }

    fn am_player(&self) -> MobjId {
        let mut p = self.consoleplayer;
        if !self.playeringame[p] {
            p = (0..4).find(|&i| self.playeringame[i]).unwrap_or(0);
        }
        self.players[p].mo
    }

    fn am_find_min_max(&mut self) {
        let (mut minx, mut miny, mut maxx, mut maxy) = (MAXINT, MAXINT, -MAXINT, -MAXINT);
        for v in &self.level.vertexes {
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
        self.am.min_x = minx;
        self.am.min_y = miny;
        self.am.max_x = maxx;
        self.am.max_y = maxy;
        let a = fixed_div(F_W << 16, maxx.wrapping_sub(minx));
        let b = fixed_div(F_H << 16, maxy.wrapping_sub(miny));
        self.am.min_scale = a.min(b);
        self.am.max_scale = 344064;
    }

    fn am_activate_new_scale(&mut self) {
        self.am.m_x = self.am.m_x.wrapping_add(self.am.m_w / 2);
        self.am.m_y = self.am.m_y.wrapping_add(self.am.m_h / 2);
        self.am.m_w = self.am_ftom(F_W);
        self.am.m_h = self.am_ftom(F_H);
        self.am.m_x = self.am.m_x.wrapping_sub(self.am.m_w / 2);
        self.am.m_y = self.am.m_y.wrapping_sub(self.am.m_h / 2);
    }

    fn am_set_scale(&mut self, s: Fixed) {
        self.am.scale = s;
        self.am.inv_scale = fixed_div(FRACUNIT, s);
    }

    fn am_change_window_loc(&mut self) {
        if self.am.pan_x != 0 || self.am.pan_y != 0 {
            self.am.follow = false;
            self.am.f_oldloc = (MAXINT, MAXINT);
        }
        self.am.m_x = self.am.m_x.wrapping_add(self.am.pan_x);
        self.am.m_y = self.am.m_y.wrapping_add(self.am.pan_y);
        let (hw, hh) = (self.am.m_w / 2, self.am.m_h / 2);
        if self.am.m_x + hw > self.am.max_x {
            self.am.m_x = self.am.max_x - hw;
        } else if self.am.m_x + hw < self.am.min_x {
            self.am.m_x = self.am.min_x - hw;
        }
        if self.am.m_y + hh > self.am.max_y {
            self.am.m_y = self.am.max_y - hh;
        } else if self.am.m_y + hh < self.am.min_y {
            self.am.m_y = self.am.min_y - hh;
        }
    }

    fn am_start(&mut self) {
        if !self.am.initialized {
            self.am.initialized = true;
            self.am.follow = true;
        }
        if self.am.stopped_by_game {
            self.am.stopped_by_game = false;
            self.cheat_key(0);
        }
        if self.am.lastlevel != self.gamemap || self.am.lastepisode != self.gameepisode {
            self.am.markpoints_used = [false; 10];
            self.am.markpointnum = 0;
            self.am_find_min_max();
            let mut s = fixed_div(self.am.min_scale, 45875);
            if s > self.am.max_scale {
                s = self.am.min_scale;
            }
            self.am_set_scale(s);
            self.am.lastlevel = self.gamemap;
            self.am.lastepisode = self.gameepisode;
        }
        self.am.pan_x = 0;
        self.am.pan_y = 0;
        self.am.zoom_mul = FRACUNIT;
        self.am.m_w = self.am_ftom(F_W);
        self.am.m_h = self.am_ftom(F_H);
        let mo = self.am_player();
        if mo != NOMOBJ {
            self.am.m_x = self.mobjs[mo as usize].x - self.am.m_w / 2;
            self.am.m_y = self.mobjs[mo as usize].y - self.am.m_h / 2;
        }
        self.am_change_window_loc();
        self.am.old_x = self.am.m_x;
        self.am.old_y = self.am.m_y;
        self.am.old_w = self.am.m_w;
        self.am.old_h = self.am.m_h;
        self.am.f_oldloc = (MAXINT, MAXINT);
        self.automapactive = true;
        self.hu.automap_hides_view = true;
    }

    /// Closes the automap because of the game (death, level end).
    pub fn am_stop(&mut self) {
        self.automapactive = false;
        self.cheat_key(0);
    }

    pub fn am_stop_new_game(&mut self) {
        self.automapactive = false;
        self.am.stopped_by_game = true;
    }

    fn am_cheat_iddt(&mut self, key: u8) -> bool {
        if self.deathmatch != 0 {
            return false;
        }
        let seq = self.defs.cheats[16].clone();
        if seq.get(self.am.cheat_pos) == Some(&key) {
            self.am.cheat_pos += 1;
            if self.am.cheat_pos == seq.len() {
                self.am.cheat_pos = 0;
                return true;
            }
        } else {
            self.am.cheat_pos = 0;
        }
        false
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
                match k {
                    KEY_RIGHTARROW | KEY_LEFTARROW | KEY_UPARROW | KEY_DOWNARROW => {
                        if !self.am.follow {
                            let d = self.am_ftom(4);
                            match k {
                                KEY_RIGHTARROW => self.am.pan_x = d,
                                KEY_LEFTARROW => self.am.pan_x = -d,
                                KEY_UPARROW => self.am.pan_y = d,
                                _ => self.am.pan_y = -d,
                            }
                        } else {
                            rc = false;
                        }
                    }
                    KEY_EQUALS => self.am.zoom_mul = 66846,
                    KEY_MINUS => self.am.zoom_mul = 64250,
                    KEY_TAB => {
                        self.viewactive = true;
                        self.hu.automap_hides_view = false;
                        self.am.overview = false;
                        self.automapactive = false;
                        self.cheat_key(0);
                    }
                    0x30 => {
                        self.am.overview = !self.am.overview;
                        if self.am.overview {
                            self.am.old_x = self.am.m_x;
                            self.am.old_y = self.am.m_y;
                            self.am.old_w = self.am.m_w;
                            self.am.old_h = self.am.m_h;
                            let s = self.am.min_scale;
                            self.am_set_scale(s);
                            self.am_activate_new_scale();
                        } else {
                            self.am.m_w = self.am.old_w;
                            self.am.m_h = self.am.old_h;
                            if self.am.follow {
                                let mo = self.am_player();
                                self.am.m_x = self.mobjs[mo as usize].x - self.am.m_w / 2;
                                self.am.m_y = self.mobjs[mo as usize].y - self.am.m_h / 2;
                            } else {
                                self.am.m_x = self.am.old_x;
                                self.am.m_y = self.am.old_y;
                            }
                            let s = fixed_div(F_W << 16, self.am.m_w);
                            self.am_set_scale(s);
                        }
                    }
                    0x66 => {
                        self.am.follow = !self.am.follow;
                        self.am.f_oldloc = (MAXINT, MAXINT);
                        let m = if self.am.follow { "follow mode on" } else { "follow mode off" };
                        self.cheat_msg_pub(m);
                    }
                    0x67 => {
                        self.am.grid = !self.am.grid;
                        let m = if self.am.grid { "grid on" } else { "grid off" };
                        self.cheat_msg_pub(m);
                    }
                    0x6d => {
                        let n = self.am.markpointnum;
                        let t = format!("{} {}", self.text("marked spot"), n);
                        self.players[self.consoleplayer].message = Some(t);
                        self.am.marks[n] = (self.am.m_x + self.am.m_w / 2, self.am.m_y + self.am.m_h / 2);
                        self.am.markpoints_used[n] = true;
                        self.am.markpointnum = (n + 1) % 10;
                    }
                    0x63 => {
                        self.am.markpoints_used = [false; 10];
                        self.am.markpointnum = 0;
                        self.cheat_msg_pub("marks cleared");
                    }
                    _ => rc = false,
                }
                if (0..256).contains(&k) && self.am_cheat_iddt(k as u8) {
                    rc = false;
                    self.am.cheating = (self.am.cheating + 1) % 3;
                }
                rc
            }
            Event::KeyUp(k) => {
                match k {
                    KEY_RIGHTARROW | KEY_LEFTARROW => {
                        if !self.am.follow {
                            self.am.pan_x = 0;
                        }
                    }
                    KEY_UPARROW | KEY_DOWNARROW => {
                        if !self.am.follow {
                            self.am.pan_y = 0;
                        }
                    }
                    KEY_EQUALS | KEY_MINUS => self.am.zoom_mul = FRACUNIT,
                    _ => {}
                }
                false
            }
            _ => false,
        }
    }

    pub fn cheat_msg_pub(&mut self, key: &str) {
        let t = self.text(key);
        self.players[self.consoleplayer].message = Some(t);
    }

    pub fn am_ticker(&mut self) {
        if !self.automapactive {
            return;
        }
        if self.am.follow {
            let mo = self.am_player();
            if mo != NOMOBJ {
                let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
                if self.am.f_oldloc != (x, y) {
                    self.am.m_x = self.am_ftom(self.am_mtof(x)) - self.am.m_w / 2;
                    self.am.m_y = self.am_ftom(self.am_mtof(y)) - self.am.m_h / 2;
                    self.am.f_oldloc = (x, y);
                }
            }
        }
        if self.am.zoom_mul != FRACUNIT {
            let mut s = fixed_mul(self.am.scale, self.am.zoom_mul);
            if s < self.am.min_scale {
                s = self.am.min_scale;
            } else if s > self.am.max_scale {
                s = self.am.max_scale;
            }
            self.am_set_scale(s);
            self.am_activate_new_scale();
        }
        if self.am.pan_x != 0 || self.am.pan_y != 0 {
            self.am_change_window_loc();
        }
    }
}
