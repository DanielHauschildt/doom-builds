//! Chapter 10 §3: the automap's state. Drawing is in the render crate.
use crate::cheat::IDDT;
use crate::game::Event;
use crate::math::*;
use crate::settings::*;
use crate::*;

pub const W: i32 = 320;
pub const H: i32 = 168;
const MAX_SCALE: i32 = 344064;

pub struct Am {
    pub active: bool,
    pub scale: i32,
    pub inv: i32,
    /// left, lower edge, width, height
    pub x: i32, pub y: i32, pub w: i32, pub h: i32,
    old: [i32; 4],
    min_x: i32, min_y: i32, max_x: i32, max_y: i32,
    min_scale: i32, max_scale: i32,
    pub follow: bool,
    pub grid: bool,
    overview: bool,
    pub cheat: i32,
    pan: (i32, i32),
    zoom: i32,
    last_level: (i32, i32),
    pub marks: [Option<(i32, i32)>; 10],
    next_mark: usize,
    pub player: usize,
    follow_at: Option<(i32, i32)>,
    was_open: bool,
}
impl Default for Am {
    fn default() -> Self {
        Am { active: false, scale: 13107, inv: 0, x: 0, y: 0, w: 0, h: 0, old: [0; 4], min_x: 0, min_y: 0, max_x: 0, max_y: 0, min_scale: 0, max_scale: MAX_SCALE,
            follow: true, grid: false, overview: false, cheat: 0, pan: (0, 0), zoom: U, last_level: (-1, -1), marks: [None; 10], next_mark: 0, player: 0,
            follow_at: None, was_open: false }
    }
}
impl Am {
    /// Pixels of a distance, and units of pixels.
    pub fn px(&self, v: i32) -> i32 { fmul(v, self.scale) >> 16 }
    pub fn units(&self, p: i32) -> i32 { fmul(p << 16, self.inv) }
    fn rescale(&mut self, scale: i32) {
        self.scale = scale;
        self.inv = fdiv(U, scale);
        self.x = self.x.wrapping_add(self.w / 2);
        self.y = self.y.wrapping_add(self.h / 2);
        self.w = self.units(W);
        self.h = self.units(H);
        self.x = self.x.wrapping_sub(self.w / 2);
        self.y = self.y.wrapping_sub(self.h / 2);
    }
    fn pan_by_keys(&mut self) {
        if self.pan != (0, 0) {
            self.follow = false;
            self.follow_at = None;
        }
        self.x = self.x.wrapping_add(self.pan.0);
        self.y = self.y.wrapping_add(self.pan.1);
        let (hw, hh) = (self.w / 2, self.h / 2);
        if self.x.wrapping_add(hw) > self.max_x { self.x = self.max_x.wrapping_sub(hw) } else if self.x.wrapping_add(hw) < self.min_x { self.x = self.min_x.wrapping_sub(hw) }
        if self.y.wrapping_add(hh) > self.max_y { self.y = self.max_y.wrapping_sub(hh) } else if self.y.wrapping_add(hh) < self.min_y { self.y = self.min_y.wrapping_sub(hh) }
    }
    fn save_window(&mut self) { self.old = [self.x, self.y, self.w, self.h]; }
}
impl Game {
    fn am_start(&mut self) {
        if self.am.was_open {
            self.close_key();
        }
        self.am.active = true;
        self.am.was_open = true;
        if self.am.last_level != (self.map, self.episode) {
            self.am.last_level = (self.map, self.episode);
            self.am.marks = [None; 10];
            self.am.next_mark = 0;
            let (mut a, mut b, mut c, mut d) = (i32::MAX, i32::MAX, -i32::MAX, -i32::MAX);
            for v in &self.verts {
                if v.x < a { a = v.x } else if v.x > c { c = v.x }
                if v.y < b { b = v.y } else if v.y > d { d = v.y }
            }
            let am = &mut self.am;
            (am.min_x, am.min_y, am.max_x, am.max_y) = (a, b, c, d);
            am.min_scale = fdiv(W << 16, c.wrapping_sub(a)).min(fdiv(H << 16, d.wrapping_sub(b)));
            am.max_scale = MAX_SCALE;
            am.scale = fdiv(am.min_scale, 45875);
            if am.scale > am.max_scale {
                am.scale = am.min_scale;
            }
            am.inv = fdiv(U, am.scale);
        }
        let l = self.localplayer;
        self.am.player = if self.ingame[l] { l } else { self.ingame.iter().position(|&g| g).unwrap_or(0) };
        let m = self.players[self.am.player].mo;
        let (px, py) = if self.obj.valid(m) { (self.obj[m].x, self.obj[m].y) } else { (0, 0) };
        let am = &mut self.am;
        am.pan = (0, 0);
        am.zoom = U;
        am.follow_at = None;
        am.w = am.units(W);
        am.h = am.units(H);
        am.x = px.wrapping_sub(am.w / 2);
        am.y = py.wrapping_sub(am.h / 2);
        am.pan_by_keys();
        am.save_window();
        self.hides_view = true;
        self.full_bar = self.full_bar.wrapping_add(1);
    }
    fn close_key(&mut self) {
        self.am.was_open = false;
        self.cheat_responder(0);
    }
    pub fn am_stop(&mut self) {
        self.am.active = false;
        self.close_key();
    }
    pub fn am_responder(&mut self, ev: &Event) -> bool {
        if !self.am.active {
            if *ev == Event::Down(KEY_TAB) {
                self.am_start();
                return true;
            }
            return false;
        }
        let l = self.localplayer;
        match *ev {
            Event::Down(k) => {
                let pan = self.am.units(4);
                let mut used = true;
                match k {
                    KEY_RIGHT | KEY_LEFT | KEY_UP | KEY_DOWN => {
                        if self.am.follow {
                            used = false;
                        } else {
                            match k { KEY_RIGHT => self.am.pan.0 = pan, KEY_LEFT => self.am.pan.0 = -pan, KEY_UP => self.am.pan.1 = pan, _ => self.am.pan.1 = -pan }
                        }
                    }
                    KEY_TAB => {
                        self.am.overview = false;
                        self.hides_view = false;
                        self.am_stop();
                    }
                    61 => self.am.zoom = 66846,
                    45 => self.am.zoom = 64250,
                    48 => {
                        self.am.overview = !self.am.overview;
                        if self.am.overview {
                            self.am.save_window();
                            let s = self.am.min_scale;
                            self.am.rescale(s);
                        } else {
                            let m = self.players[self.am.player].mo;
                            let at = if self.obj.valid(m) { (self.obj[m].x, self.obj[m].y) } else { (0, 0) };
                            let am = &mut self.am;
                            [am.x, am.y, am.w, am.h] = am.old;
                            if am.follow {
                                am.x = at.0.wrapping_sub(am.w / 2);
                                am.y = at.1.wrapping_sub(am.h / 2);
                            }
                            am.scale = fdiv(W << 16, am.w);
                            am.inv = fdiv(U, am.scale);
                        }
                    }
                    102 => {
                        self.am.follow = !self.am.follow;
                        self.am.follow_at = None;
                        self.say(l, if self.am.follow { "follow mode on" } else { "follow mode off" });
                    }
                    103 => {
                        self.am.grid = !self.am.grid;
                        self.say(l, if self.am.grid { "grid on" } else { "grid off" });
                    }
                    109 => {
                        let n = self.am.next_mark;
                        self.players[l].message = Some(format!("{} {n}", self.text("marked spot")));
                        self.am.marks[n] = Some((self.am.x.wrapping_add(self.am.w / 2), self.am.y.wrapping_add(self.am.h / 2)));
                        self.am.next_mark = (n + 1) % 10;
                    }
                    99 => {
                        self.am.marks = [None; 10];
                        self.am.next_mark = 0;
                        self.say(l, "marks cleared");
                    }
                    _ => used = false,
                }
                if (self.deathmatch == 0 || self.version <= Version::V18) && self.cheat_key(IDDT, k) {
                    self.am.cheat = (self.am.cheat + 1) % 3;
                    return false;
                }
                used
            }
            Event::Up(k) => {
                match k {
                    KEY_RIGHT | KEY_LEFT if !self.am.follow => self.am.pan.0 = 0,
                    KEY_UP | KEY_DOWN if !self.am.follow => self.am.pan.1 = 0,
                    61 | 45 => self.am.zoom = U,
                    _ => {}
                }
                false
            }
            _ => false,
        }
    }
    pub fn am_tick(&mut self) {
        if !self.am.active {
            return;
        }
        if self.am.follow {
            let m = self.players[self.am.player].mo;
            if self.obj.valid(m) {
                let at = (self.obj[m].x, self.obj[m].y);
                if self.am.follow_at != Some(at) {
                    let am = &mut self.am;
                    am.x = am.units(am.px(at.0)).wrapping_sub(am.w / 2);
                    am.y = am.units(am.px(at.1)).wrapping_sub(am.h / 2);
                    am.follow_at = Some(at);
                }
            }
        }
        let am = &mut self.am;
        if am.zoom != U {
            let s = fmul(am.scale, am.zoom);
            let s = if s < am.min_scale { am.min_scale } else { s.min(am.max_scale) };
            am.rescale(s);
        }
        if am.pan != (0, 0) {
            am.pan_by_keys();
        }
    }
}
