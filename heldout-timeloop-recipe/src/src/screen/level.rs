//! Status bar (chapter 10 §1) and automap (§3, VARIANT §3.7) drawing.
use super::*;
use crate::fixed::*;
use crate::game::automap::{F_H, F_W};
use crate::game::stbar::*;
use crate::game::*;

const ST_Y: i32 = 168;

fn face_name(i: i32) -> String {
    match i {
        ST_GODFACE => "STFGOD0".into(),
        ST_DEADFACE => "STFDEAD0".into(),
        _ => {
            let p = i / ST_FACESTRIDE;
            match i % ST_FACESTRIDE {
                o @ 0..=2 => format!("STFST{}{}", p, o),
                3 => format!("STFTR{}0", p),
                4 => format!("STFTL{}0", p),
                5 => format!("STFOUCH{}", p),
                6 => format!("STFEVL{}", p),
                _ => format!("STFKILL{}", p),
            }
        }
    }
}

const ARROW: [(i32, i32, i32, i32); 7] = [
    (-1048576, 0, 1198372, 0),
    (1198372, 0, 599186, 299593),
    (1198372, 0, 599186, -299593),
    (-1048576, 0, -1348168, 299593),
    (-1048576, 0, -1348168, -299593),
    (-748983, 0, -1048576, 299593),
    (-748983, 0, -1048576, -299593),
];

const CHEAT_ARROW: [(i32, i32, i32, i32); 16] = [
    (-1048576, 0, 1198372, 0),
    (1198372, 0, 599186, 199728),
    (1198372, 0, 599186, -199728),
    (-1048576, 0, -1348168, 199728),
    (-1048576, 0, -1348168, -199728),
    (-748983, 0, -1048576, 199728),
    (-748983, 0, -1048576, -199728),
    (-599186, 0, -599186, -199728),
    (-599186, -199728, -399458, -199728),
    (-399458, -199728, -399458, 299593),
    (-199728, 0, -199728, -199728),
    (-199728, -199728, 0, -199728),
    (0, -199728, 0, 299593),
    (199728, 299593, 199728, -171196),
    (199728, -171196, 237177, -208645),
    (237177, -208645, 319565, -171196),
];

const THING: [(i32, i32, i32, i32); 3] =
    [(-524288, -734000, 1048576, 0), (1048576, 0, -524288, 734000), (-524288, 734000, -524288, -734000)];

impl Screen {
    /// Restore a rectangle of the picture from the empty bar.
    fn st_copy_rect(&self, fb: &mut [u8], x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(0)..(y + h).min(SH) {
            for xx in x.max(0)..(x + w).min(SW) {
                let i = (yy * SW + xx) as usize;
                fb[i] = self.sbar_bg[i];
            }
        }
    }

    /// Restore the field of a graphic from the empty bar.
    fn st_erase_patch(&mut self, wad: &Wad, fb: &mut [u8], x: i32, y: i32, name: &str) {
        if let Some(p) = self.patch(wad, name) {
            self.st_copy_rect(fb, x - p.left, y - p.top, p.width, p.height);
        }
    }

    /// STlib_drawNum (§1.3).
    fn st_draw_num(&mut self, wad: &Wad, fb: &mut [u8], x0: i32, y: i32, num: i32, digits: i32, prefix: &str) {
        let Some(p0) = self.patch(wad, &format!("{}0", prefix)) else { return };
        let (w, h) = (p0.width, p0.height);
        let mut num = num;
        let neg = num < 0;
        if neg {
            if digits == 2 && num < -9 {
                num = -9;
            } else if digits == 3 && num < -99 {
                num = -99;
            }
            num = -num;
        }
        let x = x0 - digits * w;
        self.st_copy_rect(fb, x, y, w * digits, h);
        if num == 1994 {
            return;
        }
        let mut x = x0;
        if num == 0 {
            self.put(wad, fb, x - w, y, &format!("{}0", prefix));
        }
        let mut n = digits;
        while num != 0 && n > 0 {
            n -= 1;
            x -= w;
            self.put(wad, fb, x, y, &format!("{}{}", prefix, num % 10));
            num /= 10;
        }
        if neg {
            self.put(wad, fb, x - 8, y, "STTMINUS");
        }
    }

    /// ST_Drawer (§1.2).
    pub(super) fn st_draw(&mut self, game: &mut Game, fb: &mut [u8], fullscreen: bool, refresh: bool) {
        let wad = game.wad.clone();
        if self.st_generation != game.st.generation {
            self.st_generation = game.st.generation;
            self.st_arms_old = [-1; 6];
            self.st_face_old = -1;
            self.st_keys_old = [-1; 3];
        }
        let on = !fullscreen || game.automapactive;
        let refresh = game.st.firsttime || refresh;
        game.st_do_palette();
        if refresh {
            game.st.firsttime = false;
            if on {
                // the empty bar
                let mut bg = std::mem::take(&mut self.sbar_bg);
                if let Some(p) = self.patch(&wad, "STBAR") {
                    draw_patch_buf(&mut bg, SH, 0, ST_Y, &p, false);
                } else {
                    if let Some(p) = self.patch(&wad, "STMBARL") {
                        draw_patch_buf(&mut bg, SH, 0, ST_Y, &p, false);
                    }
                    if let Some(p) = self.patch(&wad, "STMBARR") {
                        draw_patch_buf(&mut bg, SH, 104, ST_Y, &p, false);
                    }
                }
                if game.netgame {
                    if let Some(p) = self.patch(&wad, &format!("STFB{}", self.start_consoleplayer)) {
                        draw_patch_buf(&mut bg, SH, 143, ST_Y, &p, false);
                    }
                }
                self.sbar_bg = bg;
                let a = (ST_Y * SW) as usize;
                fb[a..].copy_from_slice(&self.sbar_bg[a..]);
            }
        }
        if !on {
            return;
        }
        let p = game.players[game.consoleplayer].clone();
        let dm = game.deathmatch != 0;
        // numbers
        let wammo = game.info.weapons[p.readyweapon.clamp(0, 8) as usize].ammo;
        let ready = if wammo == AM_NOAMMO || !(0..4).contains(&wammo) { 1994 } else { p.ammo[wammo as usize] };
        self.st_draw_num(&wad, fb, 44, 171, ready, 3, "STTNUM");
        const AY: [i32; 4] = [173, 179, 191, 185];
        for i in 0..4 {
            self.st_draw_num(&wad, fb, 288, AY[i], p.ammo[i], 3, "STYSNUM");
            self.st_draw_num(&wad, fb, 314, AY[i], p.maxammo[i], 3, "STYSNUM");
        }
        if refresh {
            self.put(&wad, fb, 90, 171, "STTPRCNT");
        }
        self.st_draw_num(&wad, fb, 90, 171, p.health, 3, "STTNUM");
        if refresh {
            self.put(&wad, fb, 221, 171, "STTPRCNT");
        }
        self.st_draw_num(&wad, fb, 221, 171, p.armorpoints, 3, "STTNUM");
        // arms panel
        if refresh {
            if !dm {
                self.put(&wad, fb, 104, 168, "STARMS");
            } else {
                self.st_erase_patch(&wad, fb, 104, 168, "STARMS");
            }
        }
        // weapon numbers
        if !dm {
            for i in 0..6 {
                let v = p.weaponowned[i + 1] as i32;
                if self.st_arms_old[i] != v || refresh {
                    let x = 111 + (i as i32 % 3) * 12;
                    let y = 172 + (i as i32 / 3) * 10;
                    let name = |v: i32| if v != 0 { format!("STYSNUM{}", i + 2) } else { format!("STGNUM{}", i + 2) };
                    if self.st_arms_old[i] != -1 {
                        let old = name(self.st_arms_old[i]);
                        self.st_erase_patch(&wad, fb, x, y, &old);
                    }
                    self.put(&wad, fb, x, y, &name(v));
                    self.st_arms_old[i] = v;
                }
            }
        }
        // face
        let fi = game.st.faceindex;
        if self.st_face_old != fi || refresh {
            if self.st_face_old != -1 {
                let old = face_name(self.st_face_old);
                self.st_erase_patch(&wad, fb, 143, 168, &old);
            }
            self.put(&wad, fb, 143, 168, &face_name(fi));
            self.st_face_old = fi;
        }
        // keys
        for i in 0..3 {
            let v = game.st.keyboxes[i];
            if v != -1 && (self.st_keys_old[i] != v || refresh) {
                let y = 171 + i as i32 * 10;
                if self.st_keys_old[i] != -1 {
                    let old = format!("STKEYS{}", self.st_keys_old[i]);
                    self.st_erase_patch(&wad, fb, 239, y, &old);
                }
                self.put(&wad, fb, 239, y, &format!("STKEYS{}", v));
                self.st_keys_old[i] = v;
            }
        }
        if dm {
            self.st_draw_num(&wad, fb, 138, 171, game.st.fragscount, 2, "STTNUM");
        }
    }

    // ---------------- automap ----------------

    /// Draw a line given in level units (§3.7).
    fn am_mline(&self, game: &Game, fb: &mut [u8], ax: i32, ay: i32, bx: i32, by: i32, color: u8) {
        let am = &game.am;
        const LEFT: i32 = 1;
        const RIGHT: i32 = 2;
        const BOTTOM: i32 = 4;
        const TOP: i32 = 8;
        let mut o1 = 0;
        let mut o2 = 0;
        if ay > am.m_y2 {
            o1 = TOP;
        } else if ay < am.m_y {
            o1 = BOTTOM;
        }
        if by > am.m_y2 {
            o2 = TOP;
        } else if by < am.m_y {
            o2 = BOTTOM;
        }
        if o1 & o2 != 0 {
            return;
        }
        if ax < am.m_x {
            o1 |= LEFT;
        } else if ax > am.m_x2 {
            o1 |= RIGHT;
        }
        if bx < am.m_x {
            o2 |= LEFT;
        } else if bx > am.m_x2 {
            o2 |= RIGHT;
        }
        if o1 & o2 != 0 {
            return;
        }
        let mut a = (am.cxmtof(ax), am.cymtof(ay));
        let mut b = (am.cxmtof(bx), am.cymtof(by));
        let outcode = |x: i32, y: i32| {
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
        o1 = outcode(a.0, a.1);
        o2 = outcode(b.0, b.1);
        if o1 & o2 != 0 {
            return;
        }
        while o1 | o2 != 0 {
            let outside = if o1 != 0 { o1 } else { o2 };
            let tmp;
            if outside & TOP != 0 {
                let dy = a.1.wrapping_sub(b.1);
                let dx = b.0.wrapping_sub(a.0);
                tmp = (a.0.wrapping_add(dx.wrapping_mul(a.1) / dy), 0);
            } else if outside & BOTTOM != 0 {
                let dy = a.1.wrapping_sub(b.1);
                let dx = b.0.wrapping_sub(a.0);
                tmp = (a.0.wrapping_add(dx.wrapping_mul(a.1.wrapping_sub(F_H)) / dy), F_H - 1);
            } else if outside & RIGHT != 0 {
                let dy = b.1.wrapping_sub(a.1);
                let dx = b.0.wrapping_sub(a.0);
                tmp = (F_W - 1, a.1.wrapping_add(dy.wrapping_mul(F_W - 1 - a.0) / dx));
            } else {
                let dy = b.1.wrapping_sub(a.1);
                let dx = b.0.wrapping_sub(a.0);
                tmp = (0, a.1.wrapping_add(dy.wrapping_mul(a.0.wrapping_neg()) / dx));
            }
            if outside == o1 {
                a = tmp;
                o1 = outcode(a.0, a.1);
            } else {
                b = tmp;
                o2 = outcode(b.0, b.1);
            }
            if o1 & o2 != 0 {
                return;
            }
        }
        // Bresenham
        let dx = b.0 - a.0;
        let ax2 = 2 * dx.abs();
        let sx = if dx < 0 { -1 } else { 1 };
        let dy = b.1 - a.1;
        let ay2 = 2 * dy.abs();
        let sy = if dy < 0 { -1 } else { 1 };
        let (mut x, mut y) = a;
        let mut put = |x: i32, y: i32| {
            if (0..F_W).contains(&x) && (0..F_H).contains(&y) {
                fb[(y * SW + x) as usize] = color;
            }
        };
        if ax2 > ay2 {
            let mut d = ay2 - ax2 / 2;
            loop {
                put(x, y);
                if x == b.0 {
                    return;
                }
                if d >= 0 {
                    y += sy;
                    d -= ax2;
                }
                x += sx;
                d += ay2;
            }
        } else {
            let mut d = ax2 - ay2 / 2;
            loop {
                put(x, y);
                if y == b.1 {
                    return;
                }
                if d >= 0 {
                    x += sx;
                    d -= ay2;
                }
                y += sy;
                d += ax2;
            }
        }
    }

    fn am_line_character(
        &self,
        game: &Game,
        fb: &mut [u8],
        shape: &[(i32, i32, i32, i32)],
        angle: Angle,
        color: u8,
        x: Fixed,
        y: Fixed,
    ) {
        let rot = |px: i32, py: i32| -> (i32, i32) {
            if angle == 0 {
                return (px, py);
            }
            let c = cos_a(angle);
            let s = sin_a(angle);
            (
                fixed_mul(px, c).wrapping_sub(fixed_mul(py, s)),
                fixed_mul(px, s).wrapping_add(fixed_mul(py, c)),
            )
        };
        for &(ax, ay, bx, by) in shape {
            let a = rot(ax, ay);
            let b = rot(bx, by);
            self.am_mline(
                game,
                fb,
                a.0.wrapping_add(x),
                a.1.wrapping_add(y),
                b.0.wrapping_add(x),
                b.1.wrapping_add(y),
                color,
            );
        }
    }

    /// AM_Drawer (§3.5).
    pub(super) fn am_draw(&mut self, game: &Game, fb: &mut [u8]) {
        let am = &game.am;
        for i in 0..(F_W * F_H) as usize {
            fb[i] = 0;
        }
        // grid
        if am.grid {
            let blk = 128 * FRACUNIT;
            let mut start = am.m_x;
            let r = start.wrapping_sub(game.lev.bmaporgx) % blk;
            if r != 0 {
                start = start.wrapping_add(blk - r);
            }
            let end = am.m_x + am.m_w;
            let mut x = start;
            while x < end {
                self.am_mline(game, fb, x, am.m_y, x, am.m_y + am.m_h, 104);
                x += blk;
            }
            let mut start = am.m_y;
            let r = start.wrapping_sub(game.lev.bmaporgy) % blk;
            if r != 0 {
                start = start.wrapping_add(blk - r);
            }
            let end = am.m_y + am.m_h;
            let mut y = start;
            while y < end {
                self.am_mline(game, fb, am.m_x, y, am.m_x + am.m_w, y, 104);
                y += blk;
            }
        }
        // walls
        let cheating = am.cheating;
        let allmap = game.players[am.plr].powers[PW_ALLMAP] != 0;
        for l in &game.lev.lines {
            let color: Option<u8> = if cheating != 0 || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && cheating == 0 {
                    None
                } else if let Some(bs) = l.backsector {
                    let fs = &game.lev.sectors[l.frontsector];
                    let bs = &game.lev.sectors[bs];
                    if l.special == 39 {
                        Some(184)
                    } else if l.flags & ML_SECRET != 0 {
                        Some(176)
                    } else if bs.floorheight != fs.floorheight {
                        Some(64)
                    } else if bs.ceilingheight != fs.ceilingheight {
                        Some(231)
                    } else if cheating != 0 {
                        Some(96)
                    } else {
                        None
                    }
                } else {
                    Some(176)
                }
            } else if allmap && l.flags & ML_DONTDRAW == 0 {
                Some(99)
            } else {
                None
            };
            if let Some(c) = color {
                self.am_mline(game, fb, l.v1x, l.v1y, l.v2x, l.v2y, c);
            }
        }
        // players
        let body = |p: usize| game.players[p].mo.map(|m| &game.mobjs[m]);
        if !game.netgame {
            if let Some(mo) = body(am.plr) {
                let shape: &[_] = if cheating != 0 { &CHEAT_ARROW } else { &ARROW };
                self.am_line_character(game, fb, shape, mo.angle, 209, mo.x, mo.y);
            }
            // ghosts (VARIANT §3.7)
            const GHOST: [u8; 4] = [0, 96, 64, 176];
            for g in 1..4 {
                if game.playeringame[g] && game.is_ghost(g) {
                    if let Some(mo) = body(g) {
                        self.am_line_character(game, fb, &ARROW, mo.angle, GHOST[g], mo.x, mo.y);
                    }
                }
            }
        } else {
            const THEIR: [u8; 4] = [112, 96, 64, 176];
            for i in 0..4 {
                if game.deathmatch != 0 && !game.singledemo && i != am.plr {
                    continue;
                }
                if !game.playeringame[i] {
                    continue;
                }
                let color = if game.players[i].powers[PW_INVISIBILITY] != 0 { 246 } else { THEIR[i] };
                if let Some(mo) = body(i) {
                    self.am_line_character(game, fb, &ARROW, mo.angle, color, mo.x, mo.y);
                }
            }
        }
        // things
        if cheating == 2 {
            for s in 0..game.lev.numsectors.min(game.lev.sectors.len()) {
                let mut t = game.lev.sectors[s].thinglist;
                let mut guard = 0;
                while let Some(m) = t {
                    let mo = &game.mobjs[m];
                    self.am_line_character(game, fb, &THING, mo.angle, 112, mo.x, mo.y);
                    t = mo.snext;
                    guard += 1;
                    if guard > 100000 {
                        break;
                    }
                }
            }
        }
        // crosshair
        fb[(84 * SW + 160) as usize] = 96;
        // marks
        let wad = game.wad.clone();
        for i in 0..10 {
            let (mx, my) = am.markpoints[i];
            if mx != -1 {
                let fx = am.cxmtof(mx);
                let fy = am.cymtof(my);
                if fx >= 0 && fx <= F_W - 5 && fy >= 0 && fy <= F_H - 6 {
                    self.put(&wad, fb, fx, fy, &format!("AMMNUM{}", i));
                }
            }
        }
    }
}
