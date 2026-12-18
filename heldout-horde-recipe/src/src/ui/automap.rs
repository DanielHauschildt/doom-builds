//! Automap logic (chapter 10 §3). OWNER: UI-B agent.
use super::{keys, Event};
use crate::game::fixed::*;
use crate::game::*;

const F_W: i32 = 320;
const F_H: i32 = 168;
const ZOOM_IN: i32 = 66846;
const ZOOM_OUT: i32 = 64250;
const MAXINT: i32 = i32::MAX;

#[derive(Debug, Clone)]
pub struct AmState {
    pub active: bool,
    /// false after a close that fed the cheats (or never opened); `AM_Start` then closes first
    pub stopped: bool,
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
    pub min_scale: Fixed,
    pub max_scale: Fixed,
    pub scale_mtof: Fixed,
    pub scale_ftom: Fixed,
    pub paninc_x: Fixed,
    pub paninc_y: Fixed,
    pub mtof_zoommul: Fixed,
    pub ftom_zoommul: Fixed,
    pub oldloc_x: Fixed,
    pub oldloc_y: Fixed,
    pub followplayer: bool,
    pub grid: bool,
    pub bigstate: bool,
    /// 0 normal, 1 all lines, 2 lines and things
    pub cheating: i32,
    pub cheat_progress: usize,
    pub markpoints: [(Fixed, Fixed); 10],
    pub markpointnum: usize,
    /// the player the map follows
    pub plr: usize,
    /// keys with code 0 that the closing of the map fed to the cheats, not yet taken by the cheat code (§3.2)
    pub pending_cheat_zero: i32,
}

impl Default for AmState {
    fn default() -> Self {
        AmState {
            active: false,
            stopped: true,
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
            min_scale: FRACUNIT,
            max_scale: 344064,
            scale_mtof: FRACUNIT,
            scale_ftom: FRACUNIT,
            paninc_x: 0,
            paninc_y: 0,
            mtof_zoommul: FRACUNIT,
            ftom_zoommul: FRACUNIT,
            oldloc_x: MAXINT,
            oldloc_y: 0,
            followplayer: true,
            grid: false,
            bigstate: false,
            cheating: 0,
            cheat_progress: 0,
            markpoints: [(-1, 0); 10],
            markpointnum: 0,
            plr: 0,
            pending_cheat_zero: 0,
        }
    }
}

impl AmState {
    pub fn ftom(&self, x: i32) -> Fixed {
        fmul(x << 16, self.scale_ftom)
    }
    pub fn mtof(&self, x: Fixed) -> i32 {
        fmul(x, self.scale_mtof) >> 16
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
    fn min_out(&mut self) {
        self.scale_mtof = self.min_scale;
        self.scale_ftom = fdiv(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }
    fn max_out(&mut self) {
        self.scale_mtof = self.max_scale;
        self.scale_ftom = fdiv(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }
    fn change_window_loc(&mut self) {
        if self.paninc_x != 0 || self.paninc_y != 0 {
            self.followplayer = false;
            self.oldloc_x = MAXINT;
        }
        self.m_x = self.m_x.wrapping_add(self.paninc_x);
        self.m_y = self.m_y.wrapping_add(self.paninc_y);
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
    fn am_player_pos(&self) -> (Fixed, Fixed) {
        match self.players[self.ui.am.plr].mo {
            Some(m) => (self.lvl.mobjs[m].x, self.lvl.mobjs[m].y),
            None => (0, 0),
        }
    }

    /// The closing of the map gives the cheats a key with code 0 (§3.2).
    /// The cheat code (chapter 01 §9) should take `ui.am.pending_cheat_zero` keys of code 0 before its next key.
    fn am_feed_cheats(&mut self) {
        self.cheat_key(0);
    }

    /// Closes the map: by death of the local player, completion of the level or its key (feeds the cheats).
    pub fn am_stop(&mut self) {
        if !self.ui.am.active {
            return;
        }
        self.am_do_stop();
    }

    fn am_do_stop(&mut self) {
        self.ui.am.active = false;
        self.ui.am.stopped = true;
        self.am_feed_cheats();
    }

    /// Closes the map without feeding the cheats (new or loaded game, finale).
    pub fn am_close_quiet(&mut self) {
        self.ui.am.active = false;
    }

    fn am_start(&mut self) {
        if !self.ui.am.stopped {
            self.am_do_stop();
        }
        self.ui.am.stopped = false;
        if self.ui.am.lastlevel != self.gamemap || self.ui.am.lastepisode != self.gameepisode {
            self.am_level_init();
            self.ui.am.lastlevel = self.gamemap;
            self.ui.am.lastepisode = self.gameepisode;
        }
        // init variables
        let mut pnum = self.consoleplayer;
        if !self.playeringame[pnum] {
            pnum = (0..4).find(|&i| self.playeringame[i]).unwrap_or(0);
        }
        self.ui.am.plr = pnum;
        let (px, py) = self.am_player_pos();
        let am = &mut self.ui.am;
        am.active = true;
        am.oldloc_x = MAXINT;
        am.paninc_x = 0;
        am.paninc_y = 0;
        am.ftom_zoommul = FRACUNIT;
        am.mtof_zoommul = FRACUNIT;
        am.m_w = am.ftom(F_W);
        am.m_h = am.ftom(F_H);
        am.m_x = px.wrapping_sub(am.m_w / 2);
        am.m_y = py.wrapping_sub(am.m_h / 2);
        am.change_window_loc();
        am.old_m_x = am.m_x;
        am.old_m_y = am.m_y;
        am.old_m_w = am.m_w;
        am.old_m_h = am.m_h;
        self.ui.st.firsttime = true;
    }

    fn am_level_init(&mut self) {
        let am = &mut self.ui.am;
        am.markpoints = [(-1, 0); 10];
        am.markpointnum = 0;
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (MAXINT, MAXINT, -MAXINT, -MAXINT);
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
        am.min_x = min_x;
        am.min_y = min_y;
        am.max_x = max_x;
        am.max_y = max_y;
        let max_w = max_x.wrapping_sub(min_x);
        let max_h = max_y.wrapping_sub(min_y);
        let a = fdiv(F_W << 16, max_w);
        let b = fdiv(F_H << 16, max_h);
        am.min_scale = a.min(b);
        am.max_scale = fdiv(F_H << 16, 2 * 16 * FRACUNIT);
        am.scale_mtof = fdiv(am.min_scale, 45875);
        if am.scale_mtof > am.max_scale {
            am.scale_mtof = am.min_scale;
        }
        am.scale_ftom = fdiv(FRACUNIT, am.scale_mtof);
    }

    pub fn am_ticker(&mut self) {
        if !self.ui.am.active {
            return;
        }
        if self.ui.am.followplayer {
            let (px, py) = self.am_player_pos();
            let am = &mut self.ui.am;
            if am.oldloc_x != px || am.oldloc_y != py {
                am.m_x = am.ftom(am.mtof(px)).wrapping_sub(am.m_w / 2);
                am.m_y = am.ftom(am.mtof(py)).wrapping_sub(am.m_h / 2);
                am.oldloc_x = px;
                am.oldloc_y = py;
            }
        }
        let am = &mut self.ui.am;
        if am.ftom_zoommul != FRACUNIT {
            am.scale_mtof = fmul(am.scale_mtof, am.mtof_zoommul);
            am.scale_ftom = fdiv(FRACUNIT, am.scale_mtof);
            if am.scale_mtof < am.min_scale {
                am.min_out();
            } else if am.scale_mtof > am.max_scale {
                am.max_out();
            } else {
                am.activate_new_scale();
            }
        }
        if am.paninc_x != 0 || am.paninc_y != 0 {
            am.change_window_loc();
        }
    }

    pub fn ui_automap_active(&self) -> bool {
        self.ui.am.active
    }

    /// The map cheat (chapter 01 §9): cycles what the automap shows.
    pub fn am_cheat_cycle(&mut self) {
        self.ui.am.cheating = (self.ui.am.cheating + 1) % 3;
    }

    fn am_check_cheat(&mut self, code: i32) -> bool {
        let key = keys::ascii(code);
        let seq = self.info.cheats.get("Map cheat").cloned().unwrap_or_else(|| b"iddt".to_vec());
        let am = &mut self.ui.am;
        if am.cheat_progress < seq.len() && key == seq[am.cheat_progress] {
            am.cheat_progress += 1;
        } else {
            am.cheat_progress = 0;
        }
        if !seq.is_empty() && am.cheat_progress >= seq.len() {
            am.cheat_progress = 0;
            return true;
        }
        false
    }
}

/// Automap keys; true if the report was used. Called in a level (chapter 01 §2.2 step 4).
pub fn am_responder(g: &mut Game, ev: &Event) -> bool {
    if !g.ui.am.active {
        if let Event::KeyDown { code, .. } = *ev {
            if code == keys::TAB {
                g.am_start();
                g.viewactive = false;
                return true;
            }
        }
        return false;
    }
    match *ev {
        Event::KeyDown { code, .. } => {
            let mut rc = true;
            let c = keys::ascii(code);
            let am_follow = g.ui.am.followplayer;
            let cp = g.consoleplayer;
            match code {
                keys::RIGHT | keys::LEFT | keys::UP | keys::DOWN => {
                    if !am_follow {
                        let am = &mut g.ui.am;
                        let inc = am.ftom(4);
                        match code {
                            keys::RIGHT => am.paninc_x = inc,
                            keys::LEFT => am.paninc_x = -inc,
                            keys::UP => am.paninc_y = inc,
                            _ => am.paninc_y = -inc,
                        }
                    } else {
                        rc = false;
                    }
                }
                keys::MINUS => {
                    g.ui.am.mtof_zoommul = ZOOM_OUT;
                    g.ui.am.ftom_zoommul = ZOOM_IN;
                }
                keys::EQUALS => {
                    g.ui.am.mtof_zoommul = ZOOM_IN;
                    g.ui.am.ftom_zoommul = ZOOM_OUT;
                }
                keys::TAB => {
                    g.ui.am.bigstate = false;
                    g.viewactive = true;
                    g.am_stop();
                }
                _ => match c {
                    b'0' => {
                        let am = &mut g.ui.am;
                        am.bigstate = !am.bigstate;
                        if am.bigstate {
                            am.old_m_x = am.m_x;
                            am.old_m_y = am.m_y;
                            am.old_m_w = am.m_w;
                            am.old_m_h = am.m_h;
                            am.min_out();
                        } else {
                            let (px, py) = g.am_player_pos();
                            let am = &mut g.ui.am;
                            am.m_w = am.old_m_w;
                            am.m_h = am.old_m_h;
                            if !am.followplayer {
                                am.m_x = am.old_m_x;
                                am.m_y = am.old_m_y;
                            } else {
                                am.m_x = px.wrapping_sub(am.m_w / 2);
                                am.m_y = py.wrapping_sub(am.m_h / 2);
                            }
                            am.scale_mtof = fdiv(F_W << FRACBITS, am.m_w);
                            am.scale_ftom = fdiv(FRACUNIT, am.scale_mtof);
                        }
                    }
                    b'f' => {
                        g.ui.am.followplayer = !g.ui.am.followplayer;
                        g.ui.am.oldloc_x = MAXINT;
                        let t = if g.ui.am.followplayer { "follow mode on" } else { "follow mode off" };
                        g.players[cp].message = Some(g.text(t));
                    }
                    b'g' => {
                        g.ui.am.grid = !g.ui.am.grid;
                        let t = if g.ui.am.grid { "grid on" } else { "grid off" };
                        g.players[cp].message = Some(g.text(t));
                    }
                    b'm' => {
                        let n = g.ui.am.markpointnum;
                        g.players[cp].message = Some(format!("{} {}", g.text("marked spot"), n));
                        let am = &mut g.ui.am;
                        am.markpoints[n] = (am.m_x + am.m_w / 2, am.m_y + am.m_h / 2);
                        am.markpointnum = (n + 1) % 10;
                    }
                    b'c' => {
                        g.ui.am.markpoints = [(-1, 0); 10];
                        g.ui.am.markpointnum = 0;
                        g.players[cp].message = Some(g.text("marks cleared"));
                    }
                    _ => rc = false,
                },
            }
            if g.deathmatch == 0 && g.am_check_cheat(code) {
                rc = false;
                g.am_cheat_cycle();
            }
            rc
        }
        Event::KeyUp { code } => {
            let am = &mut g.ui.am;
            match code {
                keys::RIGHT | keys::LEFT => {
                    if !am.followplayer {
                        am.paninc_x = 0;
                    }
                }
                keys::UP | keys::DOWN => {
                    if !am.followplayer {
                        am.paninc_y = 0;
                    }
                }
                keys::MINUS | keys::EQUALS => {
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
