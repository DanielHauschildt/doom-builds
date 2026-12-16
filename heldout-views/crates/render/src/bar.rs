//! Chapter 10 §1: the status bar.
use crate::canvas::*;
use crate::tex::Pic;
use doom_core::st::*;
use doom_core::wad::Wad;
use doom_core::*;

/// What was drawn last, for the pictures that change only parts.
pub struct Bar {
    /// the empty bar, 320 × 32
    back: Canvas,
    starts: u32,
    full: u32,
    arms: [Option<bool>; 6],
    face: Option<i32>,
    keys: [i32; 3],
}
fn face_name(f: i32) -> String {
    match f {
        FACE_GOD => "STFGOD0".into(),
        FACE_DEAD => "STFDEAD0".into(),
        _ => {
            let p = f / 8;
            match f % 8 {
                FACE_TURN_A => format!("STFTR{p}0"),
                FACE_TURN_B => format!("STFTL{p}0"),
                FACE_OUCH => format!("STFOUCH{p}"),
                FACE_GRIN => format!("STFEVL{p}"),
                FACE_RAGE => format!("STFKILL{p}"),
                n => format!("STFST{p}{n}"),
            }
        }
    }
}
const ARMS: [(i32, i32); 6] = [(111, 172), (123, 172), (135, 172), (111, 182), (123, 182), (135, 182)];

impl Bar {
    pub fn new() -> Bar { Bar { back: Canvas::new(1), starts: 0, full: 0, arms: [None; 6], face: None, keys: [-1; 3] } }
    fn restore(&self, c: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(168)..(y + h).min(200) {
            for xx in x.max(0)..(x + w).min(320) {
                c.put(xx, yy, self.back.px[yy as usize * 320 + xx as usize]);
            }
        }
    }
    fn restore_pic(&self, c: &mut Canvas, wad: &Wad, name: &str, x: i32, y: i32) {
        let p = Pic::new(wad.lump(name));
        self.restore(c, x - p.left, y - p.top, p.w, p.h);
    }
    #[allow(clippy::too_many_arguments)]
    fn number(&self, c: &mut Canvas, wad: &Wad, font: &str, x: i32, y: i32, digits: i32, n: i32, v12: bool) {
        let zero = format!("{font}0");
        let (w, h) = (pic_w(wad, &zero), pic_h(wad, &zero));
        self.restore(c, x - digits * w, y, digits * w, h);
        if n == 1994 && !v12 || n < 0 && v12 {
            return;
        }
        let mut v = if n < 0 { (-n).min(if digits == 2 { 9 } else { 99 }) } else { n };
        let mut x = x;
        if v == 0 {
            c.pic(wad, &zero, x - w, y);
        }
        let mut left = digits;
        while v != 0 && left > 0 {
            x -= w;
            c.pic(wad, &format!("{font}{}", v % 10), x, y);
            v /= 10;
            left -= 1;
        }
        if n < 0 {
            c.pic_if(wad, "STTMINUS", x - 8, y);
        }
    }
    /// `shown`: the bar is visible. `all`: draw it completely.
    pub fn draw(&mut self, g: &Game, c: &mut Canvas, shown: bool, all: bool) {
        let mut all = all;
        if self.starts != g.st.starts {
            self.starts = g.st.starts;
            self.arms = [None; 6];
            self.face = None;
            self.keys = [-1; 3];
            all = true;
        }
        if self.full != g.full_bar {
            self.full = g.full_bar;
            all = true;
        }
        if !shown {
            return;
        }
        let wad = &g.wad;
        let p = &g.players[g.localplayer];
        if all {
            if wad.find("STBAR").is_some() {
                self.back.pic(wad, "STBAR", 0, 168);
            } else {
                self.back.pic(wad, "STMBARL", 0, 168);
                self.back.pic(wad, "STMBARR", 104, 168);
            }
            if g.netgame {
                self.back.pic(wad, &format!("STFB{}", g.player_at_start), 143, 168);
            }
            self.restore(c, 0, 168, 320, 32);
        }
        let v12 = g.version < Version::V15;
        let ammo = g.weapons[p.weapon as usize].ammo;
        if let Some(&a) = p.ammo.get(ammo as usize) {
            self.number(c, wad, "STTNUM", 44, 171, 3, a, v12);
        } else {
            let (w, h) = (pic_w(wad, "STTNUM0"), pic_h(wad, "STTNUM0"));
            self.restore(c, 44 - 3 * w, 171, 3 * w, h);
        }
        for (a, y) in [(0, 173), (1, 179), (2, 191), (3, 185)] {
            self.number(c, wad, "STYSNUM", 288, y, 3, p.ammo[a], v12);
            self.number(c, wad, "STYSNUM", 314, y, 3, p.maxammo[a], v12);
        }
        for (x, v) in [(90, p.health), (221, p.armor)] {
            if all {
                c.pic(wad, "STTPRCNT", x, 171);
            }
            self.number(c, wad, "STTNUM", x, 171, 3, v, v12);
        }
        if g.deathmatch == 0 {
            if all {
                c.pic(wad, "STARMS", 104, 168);
            }
            for (i, (x, y)) in ARMS.into_iter().enumerate() {
                let own = p.owned[i + 1];
                let name = |o: bool| format!("{}{}", if o { "STYSNUM" } else { "STGNUM" }, i + 2);
                if all || self.arms[i] != Some(own) {
                    if let Some(old) = self.arms[i] {
                        self.restore_pic(c, wad, &name(old), x, y);
                    }
                    c.pic(wad, &name(own), x, y);
                    self.arms[i] = Some(own);
                }
            }
        }
        if all || self.face != Some(g.st.face) {
            if let Some(old) = self.face {
                self.restore_pic(c, wad, &face_name(old), 143, 168);
            }
            c.pic(wad, &face_name(g.st.face), 143, 168);
            self.face = Some(g.st.face);
        }
        for i in 0..3 {
            let k = g.st.keys[i];
            let y = 171 + 10 * i as i32;
            if (all || self.keys[i] != k) && k != -1 {
                if self.keys[i] != -1 {
                    self.restore_pic(c, wad, &format!("STKEYS{}", self.keys[i]), 239, y);
                }
                c.pic(wad, &format!("STKEYS{k}"), 239, y);
                self.keys[i] = k;
            }
        }
        if g.deathmatch != 0 {
            self.number(c, wad, "STTNUM", 138, 171, 2, g.st.frags, v12);
        }
    }
    /// The complete bar of views 1 to 3: without the holes that only the old way of drawing makes.
    pub fn draw_fresh(&mut self, g: &Game, c: &mut Canvas) {
        self.arms = [None; 6];
        self.face = None;
        self.keys = [-1; 3];
        self.draw(g, c, true, true);
    }
}
