//! Automap state, keys and drawing (chapter 10 §3). Draws into a 320x200 canvas.
#![allow(dead_code)]
use super::keys::*;
use crate::fixed::*;
use crate::game::defs::*;
use crate::game::Game;

pub const F_W: i32 = 320;
pub const F_H: i32 = 168;

pub struct Automap {
    pub scale: Fixed,
    pub inv: Fixed,
    pub x: Fixed,
    pub y: Fixed,
    pub w: Fixed,
    pub h: Fixed,
    pub min_scale: Fixed,
    pub max_scale: Fixed,
    pub minx: Fixed,
    pub miny: Fixed,
    pub maxx: Fixed,
    pub maxy: Fixed,
    pub follow: bool,
    pub grid: bool,
    pub cheating: i32,
    pub overview: bool,
    pub old: (Fixed, Fixed, Fixed, Fixed),
    pub pan: (Fixed, Fixed),
    pub zoom: Fixed,
    pub marks: Vec<Option<(Fixed, Fixed)>>,
    pub markpointnum: usize,
    pub last_level: (i32, i32),
    pub last_body: (Fixed, Fixed),
    pub iddt_progress: usize,
}

impl Automap {
    pub fn new() -> Automap {
        Automap {
            scale: FRACUNIT / 5,
            inv: 5 * FRACUNIT,
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            min_scale: 0,
            max_scale: 344064,
            minx: 0,
            miny: 0,
            maxx: 0,
            maxy: 0,
            follow: true,
            grid: false,
            cheating: 0,
            overview: false,
            old: (0, 0, 0, 0),
            pan: (0, 0),
            zoom: FRACUNIT,
            marks: vec![None; 10],
            markpointnum: 0,
            last_level: (-1, -1),
            last_body: (i32::MIN, i32::MIN),
            iddt_progress: 0,
        }
    }

    fn ftom(&self, x: i32) -> Fixed {
        fixed_mul(x << 16, self.inv)
    }
    fn mtof(&self, x: Fixed) -> i32 {
        fixed_mul(x, self.scale) >> 16
    }

    fn player_body(game: &Game) -> Option<MobjId> {
        let p = if game.playeringame[game.consoleplayer] { game.consoleplayer } else { (0..4).find(|&i| game.playeringame[i]).unwrap_or(0) };
        let m = game.players[p].mo;
        if m == NONE { None } else { Some(m) }
    }

    fn find_limits(&mut self, game: &Game) {
        self.minx = i32::MAX;
        self.miny = i32::MAX;
        self.maxx = -i32::MAX;
        self.maxy = -i32::MAX;
        for &(x, y) in &game.vertexes {
            if x < self.minx {
                self.minx = x;
            } else if x > self.maxx {
                self.maxx = x;
            }
            if y < self.miny {
                self.miny = y;
            } else if y > self.maxy {
                self.maxy = y;
            }
        }
        let a = fixed_div(F_W << 16, self.maxx.wrapping_sub(self.minx).max(1));
        let b = fixed_div(F_H << 16, self.maxy.wrapping_sub(self.miny).max(1));
        self.min_scale = a.min(b);
        self.max_scale = 344064;
    }

    fn rescale(&mut self) {
        self.x = self.x.wrapping_add(self.w / 2);
        self.y = self.y.wrapping_add(self.h / 2);
        self.inv = fixed_div(FRACUNIT, self.scale.max(1));
        self.w = self.ftom(F_W);
        self.h = self.ftom(F_H);
        self.x = self.x.wrapping_sub(self.w / 2);
        self.y = self.y.wrapping_sub(self.h / 2);
    }

    pub fn open(&mut self, game: &mut Game) {
        let lv = (game.gameepisode, game.gamemap);
        if lv != self.last_level {
            self.marks = vec![None; 10];
            self.markpointnum = 0;
            self.find_limits(game);
            self.scale = fixed_div(self.min_scale, 45875);
            if self.scale > self.max_scale {
                self.scale = self.min_scale;
            }
            self.inv = fixed_div(FRACUNIT, self.scale.max(1));
            self.last_level = lv;
        }
        self.pan = (0, 0);
        self.zoom = FRACUNIT;
        self.w = self.ftom(F_W);
        self.h = self.ftom(F_H);
        if let Some(b) = Self::player_body(game) {
            let m = &game.mobjs[b as usize];
            self.x = m.x.wrapping_sub(self.w / 2);
            self.y = m.y.wrapping_sub(self.h / 2);
        }
        self.limit_center();
        self.old = (self.x, self.y, self.w, self.h);
        self.last_body = (i32::MIN, i32::MIN);
        game.automapactive = true;
        game.flow.automap_hides = true;
    }

    pub fn close(&mut self, game: &mut Game) {
        game.automapactive = false;
        game.cheat_key(0);
    }

    fn limit_center(&mut self) {
        let cx = self.x.wrapping_add(self.w / 2);
        let cy = self.y.wrapping_add(self.h / 2);
        if cx > self.maxx {
            self.x = self.maxx - self.w / 2;
        } else if cx < self.minx {
            self.x = self.minx - self.w / 2;
        }
        if cy > self.maxy {
            self.y = self.maxy - self.h / 2;
        } else if cy < self.miny {
            self.y = self.miny - self.h / 2;
        }
    }

    /// Returns true if the key was used up.
    pub fn key(&mut self, game: &mut Game, key: i32, down: bool) -> bool {
        if !game.automapactive {
            if down && key == KEY_TAB {
                self.open(game);
                return true;
            }
            return false;
        }
        if !down {
            match key {
                KEY_RIGHTARROW | KEY_LEFTARROW => {
                    if !self.follow {
                        self.pan.0 = 0;
                    }
                }
                KEY_UPARROW | KEY_DOWNARROW => {
                    if !self.follow {
                        self.pan.1 = 0;
                    }
                }
                KEY_MINUS | KEY_EQUALS => self.zoom = FRACUNIT,
                _ => {}
            }
            return false;
        }
        // iddt
        if game.deathmatch == 0 {
            let seq = b"iddt";
            let k = (key as u8).to_ascii_lowercase();
            if seq[self.iddt_progress] == k {
                self.iddt_progress += 1;
                if self.iddt_progress == 4 {
                    self.iddt_progress = 0;
                    self.cheating = (self.cheating + 1) % 3;
                    return false;
                }
            } else {
                self.iddt_progress = 0;
            }
        }
        let cp = game.consoleplayer;
        let msg = |g: &mut Game, k: &str| {
            let t = g.info.text(k);
            g.message(cp, &t);
        };
        match key {
            KEY_RIGHTARROW | KEY_LEFTARROW | KEY_UPARROW | KEY_DOWNARROW if !self.follow => {
                let d = self.ftom(4);
                match key {
                    KEY_RIGHTARROW => self.pan.0 = d,
                    KEY_LEFTARROW => self.pan.0 = -d,
                    KEY_UPARROW => self.pan.1 = d,
                    _ => self.pan.1 = -d,
                }
                true
            }
            KEY_EQUALS => {
                self.zoom = 66846;
                true
            }
            KEY_MINUS => {
                self.zoom = 64250;
                true
            }
            KEY_TAB => {
                self.overview = false;
                self.close(game);
                true
            }
            k if k == b'0' as i32 => {
                self.overview = !self.overview;
                if self.overview {
                    self.old = (self.x, self.y, self.w, self.h);
                    self.scale = self.min_scale;
                    self.rescale();
                } else {
                    self.x = self.old.0;
                    self.y = self.old.1;
                    self.w = self.old.2;
                    self.h = self.old.3;
                    if self.follow {
                        if let Some(b) = Self::player_body(game) {
                            let m = &game.mobjs[b as usize];
                            self.x = m.x.wrapping_sub(self.w / 2);
                            self.y = m.y.wrapping_sub(self.h / 2);
                        }
                    }
                    self.scale = fixed_div(F_W << 16, self.w.max(1));
                    self.inv = fixed_div(FRACUNIT, self.scale.max(1));
                }
                true
            }
            k if k == b'f' as i32 => {
                self.follow = !self.follow;
                self.last_body = (i32::MIN, i32::MIN);
                msg(game, if self.follow { "follow mode on" } else { "follow mode off" });
                true
            }
            k if k == b'g' as i32 => {
                self.grid = !self.grid;
                msg(game, if self.grid { "grid on" } else { "grid off" });
                true
            }
            k if k == b'm' as i32 => {
                let t = format!("{} {}", game.info.text("marked spot"), self.markpointnum);
                game.message(cp, &t);
                self.marks[self.markpointnum] = Some((self.x + self.w / 2, self.y + self.h / 2));
                self.markpointnum = (self.markpointnum + 1) % 10;
                true
            }
            k if k == b'c' as i32 => {
                self.marks = vec![None; 10];
                self.markpointnum = 0;
                msg(game, "marks cleared");
                true
            }
            _ => false,
        }
    }

    pub fn tic(&mut self, game: &Game) {
        if self.follow {
            if let Some(b) = Self::player_body(game) {
                let m = &game.mobjs[b as usize];
                if (m.x, m.y) != self.last_body {
                    self.x = self.ftom(self.mtof(m.x)).wrapping_sub(self.w / 2);
                    self.y = self.ftom(self.mtof(m.y)).wrapping_sub(self.h / 2);
                    self.last_body = (m.x, m.y);
                }
            }
        }
        if self.zoom != FRACUNIT {
            self.scale = fixed_mul(self.scale, self.zoom);
            if self.scale < self.min_scale {
                self.scale = self.min_scale;
            } else if self.scale > self.max_scale {
                self.scale = self.max_scale;
            }
            self.rescale();
        }
        if self.pan != (0, 0) {
            self.follow = false;
            self.x = self.x.wrapping_add(self.pan.0);
            self.y = self.y.wrapping_add(self.pan.1);
            self.limit_center();
        }
    }

    // ---- drawing (§3.5 - §3.7) ----
    fn line(&self, c: &mut [u16], mut a: (Fixed, Fixed), mut b: (Fixed, Fixed), color: u8) {
        let top = self.y.wrapping_add(self.h);
        let right = self.x.wrapping_add(self.w);
        if (a.1 > top && b.1 > top) || (a.1 < self.y && b.1 < self.y) || (a.0 < self.x && b.0 < self.x) || (a.0 > right && b.0 > right) {
            return;
        }
        let tp = |p: (Fixed, Fixed)| -> (i32, i32) { (self.mtof(p.0.wrapping_sub(self.x)), F_H - self.mtof(p.1.wrapping_sub(self.y))) };
        let (mut p1, mut p2) = (tp(a), tp(b));
        let code = |p: (i32, i32)| -> i32 {
            let mut o = 0;
            if p.1 < 0 {
                o |= 1;
            } else if p.1 >= F_H {
                o |= 2;
            }
            if p.0 < 0 {
                o |= 4;
            } else if p.0 >= F_W {
                o |= 8;
            }
            o
        };
        let (mut o1, mut o2) = (code(p1), code(p2));
        if o1 & o2 != 0 {
            return;
        }
        while o1 | o2 != 0 {
            let out = if o1 != 0 { o1 } else { o2 };
            let (dx, dy) = (p2.0 - p1.0, p2.1 - p1.1);
            let np = if out & 1 != 0 {
                (p1.0 + if dy != 0 { (dx * p1.1) / (p1.1 - p2.1) } else { 0 }, 0)
            } else if out & 2 != 0 {
                (p1.0 + if dy != 0 { (dx * (p1.1 - F_H)) / (p1.1 - p2.1) } else { 0 }, F_H - 1)
            } else if out & 8 != 0 {
                (F_W - 1, p1.1 + if dx != 0 { (dy * (F_W - 1 - p1.0)) / dx } else { 0 })
            } else {
                (0, p1.1 + if dx != 0 { (dy * (-p1.0)) / dx } else { 0 })
            };
            if out == o1 {
                p1 = np;
                o1 = code(p1);
            } else {
                p2 = np;
                o2 = code(p2);
            }
            if o1 & o2 != 0 {
                return;
            }
        }
        let _ = (&mut a, &mut b);
        // Bresenham as §3.7 step 4
        let (dx, dy) = (p2.0 - p1.0, p2.1 - p1.1);
        let ax = 2 * dx.abs();
        let ay = 2 * dy.abs();
        let sx = dx.signum();
        let sy = dy.signum();
        let (mut x, mut y) = p1;
        let mut put = |x: i32, y: i32| {
            if (0..F_W).contains(&x) && (0..F_H).contains(&y) {
                c[(y * 320 + x) as usize] = color as u16;
            }
        };
        if ax > ay {
            let mut d = ay - ax / 2;
            loop {
                put(x, y);
                if x == p2.0 {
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
                if y == p2.1 {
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

    fn shape(&self, c: &mut [u16], lines: &[((i32, i32), (i32, i32))], scale: Fixed, angle: Angle, x: Fixed, y: Fixed, color: u8) {
        let rot = |p: (i32, i32)| -> (Fixed, Fixed) {
            let (mut px, mut py) = (p.0, p.1);
            if scale != 0 {
                px = fixed_mul(px, scale);
                py = fixed_mul(py, scale);
            }
            if angle != 0 {
                let an = (angle >> ANGLETOFINESHIFT) as usize;
                let nx = fixed_mul(px, finecosine(an)).wrapping_sub(fixed_mul(py, finesine(an)));
                let ny = fixed_mul(px, finesine(an)).wrapping_add(fixed_mul(py, finecosine(an)));
                px = nx;
                py = ny;
            }
            (px.wrapping_add(x), py.wrapping_add(y))
        };
        for &(a, b) in lines {
            self.line(c, rot(a), rot(b), color);
        }
    }

    pub fn draw(&self, game: &Game, c: &mut [u16]) {
        for y in 0..F_H {
            for x in 0..F_W {
                c[(y * 320 + x) as usize] = 0;
            }
        }
        if self.grid {
            let bx = game.bmaporgx;
            let by = game.bmaporgy;
            let unit = 128 << 16;
            let mut start = self.x;
            let r = (start.wrapping_sub(bx)) % unit;
            if r != 0 {
                start = start.wrapping_add(unit - r);
            }
            let mut x = start;
            while x < self.x.wrapping_add(self.w) {
                self.line(c, (x, self.y), (x, self.y.wrapping_add(self.h)), 104);
                x = x.wrapping_add(unit);
            }
            let mut start = self.y;
            let r = (start.wrapping_sub(by)) % unit;
            if r != 0 {
                start = start.wrapping_add(unit - r);
            }
            let mut y = start;
            while y < self.y.wrapping_add(self.h) {
                self.line(c, (self.x, y), (self.x.wrapping_add(self.w), y), 104);
                y = y.wrapping_add(unit);
            }
        }
        let cp = game.consoleplayer;
        let allmap = game.players[cp].powers[PW_ALLMAP] != 0;
        for l in &game.lines {
            let color = if self.cheating == 0 && l.flags & ML_DONTDRAW != 0 {
                None
            } else if self.cheating == 0 && l.flags & ML_MAPPED == 0 {
                if allmap { Some(99) } else { None }
            } else if l.backsector.is_none() {
                Some(176)
            } else if l.special == 39 {
                Some(184)
            } else if l.flags & ML_SECRET != 0 {
                Some(176)
            } else {
                let f = &game.sectors[l.frontsector];
                let b = &game.sectors[l.backsector.unwrap()];
                if f.floorheight != b.floorheight {
                    Some(64)
                } else if f.ceilingheight != b.ceilingheight {
                    Some(231)
                } else if self.cheating != 0 {
                    Some(96)
                } else {
                    None
                }
            };
            if let Some(col) = color {
                self.line(c, l.v1, l.v2, col);
            }
        }
        const ARROW: [((i32, i32), (i32, i32)); 7] = [
            ((-1048576, 0), (1198372, 0)),
            ((1198372, 0), (599186, 299593)),
            ((1198372, 0), (599186, -299593)),
            ((-1048576, 0), (-1348168, 299593)),
            ((-1048576, 0), (-1348168, -299593)),
            ((-748983, 0), (-1048576, 299593)),
            ((-748983, 0), (-1048576, -299593)),
        ];
        const CHEAT_ARROW: [((i32, i32), (i32, i32)); 16] = [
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
        const THING: [((i32, i32), (i32, i32)); 3] =
            [((-524288, -734000), (1048576, 0)), ((1048576, 0), (-524288, 734000)), ((-524288, 734000), (-524288, -734000))];
        if !game.netgame {
            if let Some(b) = Self::player_body(game) {
                let m = &game.mobjs[b as usize];
                if self.cheating != 0 {
                    self.shape(c, &CHEAT_ARROW, 0, m.angle, m.x, m.y, 209);
                } else {
                    self.shape(c, &ARROW, 0, m.angle, m.x, m.y, 209);
                }
            }
        } else {
            const COLORS: [u8; 4] = [112, 96, 64, 176];
            for p in 0..4 {
                if !game.playeringame[p] || (game.deathmatch != 0 && !game.singledemo && p != cp) {
                    continue;
                }
                let mo = game.players[p].mo;
                if mo == NONE {
                    continue;
                }
                let m = &game.mobjs[mo as usize];
                let col = if game.players[p].powers[PW_INVISIBILITY] != 0 { 246 } else { COLORS[p] };
                self.shape(c, &ARROW, 0, m.angle, m.x, m.y, col);
            }
        }
        if self.cheating == 2 {
            for s in &game.sectors {
                let mut t = s.thinglist;
                let mut guard = 0;
                while t != NONE && guard < 10000 {
                    let m = &game.mobjs[t as usize];
                    self.shape(c, &THING, 0, m.angle, m.x, m.y, 112);
                    t = m.snext;
                    guard += 1;
                }
            }
        }
        c[84 * 320 + 160] = 96;
    }

    /// Mark positions in canvas coordinates, for the `ammnum` graphics.
    pub fn mark_points(&self) -> Vec<(usize, i32, i32)> {
        let mut v = Vec::new();
        for (i, m) in self.marks.iter().enumerate() {
            if let Some((x, y)) = m {
                let fx = self.mtof(x.wrapping_sub(self.x));
                let fy = F_H - self.mtof(y.wrapping_sub(self.y));
                if (0..=315).contains(&fx) && (0..=162).contains(&fy) {
                    v.push((i, fx, fy));
                }
            }
        }
        v
    }
}
