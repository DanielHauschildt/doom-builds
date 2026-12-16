//! Chapter 17: the views 1 to 3. What they share: state between pictures, textures, objects, light.
use crate::first::sprite_frame;
use crate::geo::*;
use crate::tex::{at, flat, strips, Pic, Textures};
use doom_core::game::Aim;
use doom_core::math::*;
use doom_core::tables::*;
use doom_core::*;

pub const W: usize = 640;
pub const H: usize = 336;
pub const MID: f64 = 168.0;
/// Added to the nearness of what is visible, so that what is only known never hides it.
const VISIBLE: f32 = 262144.0;

/// A decoded picture, column by column, −1 for holes.
pub struct Spr { w: i32, h: i32, left: i32, top: i32, px: Vec<i16> }
fn decode(d: &[u8]) -> Spr {
    let p = Pic::new(d);
    let mut h = p.h.max(1);
    for x in 0..p.w {
        strips(d, p.col(x), |row, _, n| h = h.max(row + n as i32));
    }
    let mut px = vec![-1i16; (p.w * h) as usize];
    for x in 0..p.w {
        strips(d, p.col(x), |row, src, n| {
            for k in 0..n {
                px[(x * h + row) as usize + k] = at(d, (src + k) as i64) as i16;
            }
        });
    }
    Spr { w: p.w, h, left: p.left, top: p.top, px }
}
/// An object to be drawn: which picture, where on the screen, how near.
struct Item {
    id: Id,
    lump: usize,
    flip: bool,
    /// screen place of the object's point, pixels for each unit
    x: f64,
    y: f64,
    scale: f64,
    near: f32,
    /// light table, or −1 for a shadow
    table: i32,
    color: u32,
    /// height of the floor it stands on
    floor: i32,
    /// drawn like a chess board where something hides it
    kept: bool,
    /// only every second pixel, whatever hides it
    half: bool,
}
pub struct Colors { white: u8, light: u8, middle: u8, dark: u8, brown: u8, keys: [u8; 3], aim: u8 }

pub struct Views {
    sprites: Vec<Option<Box<Spr>>>,
    geo: Option<Geo>,
    level: u32,
    known: [Known; 4],
    sight: Sight,
    /// what the camera belongs to: view, player, level, teleports
    key: (i32, usize, u32, u32),
    /// smoothed height: the body's z in view 1, the player's floor in views 2 and 3
    height: f64,
    /// view 1: how far the camera is from the body
    dist: f64,
    z: Vec<f32>,
    own: Vec<i32>,
    colors: Colors,
    cross: Vec<Cross>,
}
/// What a picture is made of and from.
struct Pict<'a> { g: &'a Game, t: &'a Textures, maps: &'a [u8], scr: &'a mut [u8], z: &'a mut [f32], own: &'a mut [i32], geo: &'a Geo, extra: i32, fixed: i32 }

fn palette_color(pal: &[u8], r: i32, g: i32, b: i32) -> u8 {
    (0..256).min_by_key(|&i| (0..3).map(|k| (pal[i * 3 + k] as i32 - [r, g, b][k]).pow(2)).sum::<i32>()).unwrap() as u8
}
#[inline]
fn row(y: f64) -> i32 { (y - 0.5).ceil().clamp(-1e6, 1e6) as i32 }
fn follow(now: &mut f64, to: f64, least: f64, most: f64) {
    let d = to - *now;
    *now += if d.abs() <= least { d } else { d.signum() * (d.abs() / 4.0).max(least) };
    *now = now.clamp(to - most, to + most);
}
/// Textures as the new views show them: what is lower than 128 repeats by its own height.
#[inline]
fn texel(t: &crate::tex::Tex, col: i32, v: f64) -> i16 {
    let h = t.h.max(1);
    let r = (v.floor() as i32).rem_euclid(if h < 128 { h } else { 128 });
    t.clean[((col & t.mask) * h + r) as usize]
}
/// Place of the textures of a side: row 0 of the upper, lower and middle texture (chapter 09 §5.3 and §10).
struct Parts { up: Option<(i32, f64)>, low: Option<(i32, f64)>, mid: Option<(i32, f64)>, xoff: f64 }
fn parts(g: &Game, li: usize, s: usize) -> Parts {
    let l = &g.lines[li];
    let side = &g.sides[l.side[s] as usize];
    let (n, f) = if s == 0 { (l.front, l.back) } else { (l.back, l.front) };
    let near = &g.sectors[n as usize];
    let yoff = fl(side.yoff);
    let tex = |n: i32, f: &dyn Fn(f64) -> f64| {
        (n != 0).then(|| {
            let n = g.textrans[n as usize];
            (n, f(g.res.textures[n as usize].height as f64) + yoff)
        })
    };
    let (top, bottom) = (l.flags & ML_DONTPEGTOP != 0, l.flags & ML_DONTPEGBOTTOM != 0);
    let (nc, nf) = (fl(near.ceil), fl(near.floor));
    if f < 0 {
        return Parts { up: None, low: None, mid: tex(side.mid, &|h| if bottom { nf + h } else { nc }), xoff: fl(side.xoff) };
    }
    let far = &g.sectors[f as usize];
    let (fc, ff) = (fl(far.ceil), fl(far.floor));
    let sky = g.res.sky_flat;
    let ftop = if near.ceilpic == sky && far.ceilpic == sky { fc } else { nc };
    Parts {
        up: tex(side.top, &|h| if top { ftop } else { fc + h }),
        low: tex(side.bottom, &|_| if bottom { ftop } else { ff }),
        mid: tex(side.mid, &|h| if bottom { nf.max(ff) + h } else { nc.min(fc) }),
        xoff: fl(side.xoff),
    }
}
fn need(g: &Game, t: &mut Textures) {
    for s in &g.sides {
        for n in [s.top, s.bottom, s.mid] {
            if n != 0 {
                t.need(&g.wad, &g.res, g.textrans[n as usize]);
            }
        }
    }
    t.need(&g.wad, &g.res, g.textrans[g.sky as usize]);
}

impl Views {
    pub fn new(pal: &[u8]) -> Views {
        let c = |r, g, b| palette_color(pal, r, g, b);
        Views {
            sprites: vec![], geo: None, level: u32::MAX, known: Default::default(), sight: Sight::new(), key: (-1, 0, 0, 0), height: 0.0, dist: 0.0,
            z: vec![0.0; W * H], own: vec![-1; W * H],
            colors: Colors { white: c(255, 255, 255), light: c(190, 190, 190), middle: c(120, 120, 120), dark: c(72, 72, 72), brown: c(150, 95, 45),
                keys: [c(60, 60, 255), c(250, 230, 60), c(230, 0, 0)], aim: c(150, 0, 0) },
            cross: vec![],
        }
    }
    fn new_level(&mut self, g: &Game) {
        if self.level != g.level_starts || self.geo.is_none() {
            self.level = g.level_starts;
            let geo = Geo::new(g);
            for k in &mut self.known {
                k.clear(&geo);
            }
            self.geo = Some(geo);
            self.key.0 = -1;
        }
    }
    pub fn after_tic(&mut self, g: &Game) {
        if g.phase != Phase::Level || g.lines.is_empty() {
            return;
        }
        self.new_level(g);
        let geo = self.geo.as_ref().unwrap();
        let mut doors = 0u64;
        for i in 0..g.lines.len() {
            doors = doors.wrapping_mul(0x100_0000_01b3) ^ blocks_sight(g, i) as u64;
        }
        for p in 0..4 {
            if g.ingame[p] && g.obj.valid(g.players[p].mo) {
                let o = &g.obj[g.players[p].mo];
                self.known[p].update(g, geo, &mut self.sight, o.x, o.y, doors);
            }
        }
        if g.view != 0 && !self.place(g) {
            let o = &g.obj[g.players[g.viewplayer].mo];
            if g.view == 1 {
                follow(&mut self.height, fl(o.z), 1.0, 24.0);
                self.dist = self.free_way(g).min(self.dist + 8.0);
            } else {
                follow(&mut self.height, fl(o.floorz), 4.0, 1e9);
                self.height = self.height.clamp(fl(o.z) - 64.0, fl(o.z) + 64.0);
            }
        }
    }
    /// Puts the camera at its place if it can't move there smoothly. True if it did.
    fn place(&mut self, g: &Game) -> bool {
        let key = (g.view, g.viewplayer, g.level_starts, g.teleports[g.viewplayer]);
        if key == self.key {
            return false;
        }
        self.key = key;
        let o = &g.obj[g.players[g.viewplayer].mo];
        self.height = fl(if g.view == 1 { o.z } else { o.floorz });
        if g.view == 1 {
            self.dist = self.free_way(g);
        }
        true
    }
    /// The way from the body to the camera of view 1: direction and whole length.
    fn way(g: &Game) -> (f64, f64, f64) {
        let o = &g.obj[g.players[g.viewplayer].mo];
        let a = o.angle as f64 * (std::f64::consts::TAU / 4294967296.0);
        let (s, c) = a.sin_cos();
        let (x, y) = (-112.0 * c + 20.0 * s, -112.0 * s - 20.0 * c);
        let l = x.hypot(y);
        (x / l, y / l, l)
    }
    /// How far from the body the camera can be.
    fn free_way(&mut self, g: &Game) -> f64 {
        let (dx, dy, len) = Self::way(g);
        let o = &g.obj[g.players[g.viewplayer].mo];
        let h = self.height + 53.0;
        let mut d = len;
        self.geo.as_ref().unwrap().ray(fl(o.x), fl(o.y), dx, dy, len + 8.0, &mut self.cross, |c| {
            let free = opening(g, c.line as usize).is_some_and(|(a, b)| a < h && h < b);
            if !free {
                d = d.min((c.t - 8.0).max(0.0));
            }
            free
        });
        d
    }
    pub fn draw(&mut self, g: &mut Game, t: &mut Textures, maps: &[u8], scr: &mut [u8]) {
        let scr = &mut scr[..W * H];
        scr.fill(0);
        if g.lines.is_empty() {
            return;
        }
        self.new_level(g);
        self.place(g);
        need(g, t);
        if self.sprites.len() < g.wad.lumps.len() {
            self.sprites.resize_with(g.wad.lumps.len(), || None);
        }
        let aim = {
            let g = &*g;
            let p = &g.players[g.viewplayer];
            let (mut z, mut own) = (std::mem::take(&mut self.z), std::mem::take(&mut self.own));
            own.fill(-1);
            let geo = self.geo.take().unwrap();
            let mut pic = Pict { g, t, maps, scr, z: &mut z, own: &mut own, geo: &geo, extra: p.extralight, fixed: p.fixedcolormap };
            let aim = match g.view {
                1 => {
                    self.third(&mut pic);
                    Aim::Nothing
                }
                _ => self.flat_view(&mut pic, g.view == 2),
            };
            (self.z, self.own, self.geo) = (z, own, Some(geo));
            aim
        };
        g.input.aim = aim;
    }
    fn sprite(&mut self, g: &Game, lump: usize) -> &Spr { self.sprites[lump].get_or_insert_with(|| Box::new(decode(g.wad.data(lump)))) }

    // ---- objects ----
    /// The picture of an object seen in direction `a`.
    fn picture(g: &Game, o: &Obj, a: u32) -> (usize, bool) {
        let f = sprite_frame(g, o.sprite, o.frame);
        let rot = if f.rotate { (a.wrapping_sub(o.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize } else { 0 };
        (f.lump[rot] as usize, f.flip[rot])
    }
    /// Draws an object where nothing nearer is, and tells whether the point `at` is on its picture.
    /// `over`: only the hidden pixels, like a chess board.
    fn object(&mut self, p: &mut Pict, o: &Item, over: bool, at: (i32, i32)) -> bool {
        let g = p.g;
        let s = self.sprite(g, o.lump);
        let left = o.x - if o.flip { s.w - s.left } else { s.left } as f64 * o.scale;
        let left = if o.flip { left } else { left };
        let top = o.y - s.top as f64 * o.scale;
        let (x1, x2) = (row(left).max(0), row(left + s.w as f64 * o.scale).min(W as i32));
        let (y1, y2) = (row(top).max(0), row(top + s.h as f64 * o.scale).min(H as i32));
        let inv = 1.0 / o.scale;
        let to = [0x70, 0x60, 0x40, 0x20][o.color as usize];
        let map = &p.maps[if o.table < 0 { 6 } else { o.table as usize } * 256..][..256];
        let mut hit = false;
        for x in x1..x2 {
            let mut c = (((x as f64 + 0.5 - left) * inv) as i32).clamp(0, s.w - 1);
            if o.flip {
                c = s.w - 1 - c;
            }
            let col = &s.px[(c * s.h) as usize..][..s.h as usize];
            for y in y1..y2 {
                let r = (((y as f64 + 0.5 - top) * inv) as usize).min(s.h as usize - 1);
                let v = col[r];
                if v < 0 {
                    continue;
                }
                hit |= (x, y) == at;
                let i = y as usize * W + x as usize;
                let chess = (x + y) & 1 == 0;
                if o.half {
                    if !chess {
                        continue;
                    }
                } else {
                    let own = p.own[i];
                    let free = o.near >= p.z[i] || own >= 0 && (o.near > p.z[i] - VISIBLE / 2.0 && g.sectors[own as usize].floor == o.floor);
                    if free == over || over && !chess {
                        continue;
                    }
                }
                if o.table < 0 {
                    p.scr[i] = map[p.scr[i] as usize];
                    continue;
                }
                let mut v = v as u8;
                if o.color != 0 && v & 0xf0 == 0x70 {
                    v = to | v & 15;
                }
                p.scr[i] = map[v as usize];
                if !over && !o.half {
                    p.z[i] = o.near;
                    p.own[i] = -1;
                }
            }
        }
        hit
    }
    /// All objects: first the solid ones, then the shadows, then what must not get lost.
    fn objects(&mut self, p: &mut Pict, items: &mut [Item], pointer: Option<(i32, i32)>) -> Option<Id> {
        items.sort_by(|a, b| a.near.total_cmp(&b.near));
        let at = pointer.unwrap_or((-1, -1));
        let mut on = None;
        let body = p.g.players[p.g.viewplayer].mo;
        for shadow in [false, true] {
            for o in items.iter().filter(|o| (o.table < 0) == shadow) {
                // the nearest one under the pointer counts
                if self.object(p, o, false, at) && o.id != body && living(&p.g.obj[o.id]) {
                    on = Some(match on { Some((n, i)) if n > o.near => (n, i), _ => (o.near, o.id) });
                }
            }
        }
        for o in items.iter().filter(|o| o.kept && !o.half && o.id != body) {
            self.object(p, o, true, at);
        }
        if let Some(o) = items.iter().find(|o| o.id == body && !o.half) {
            self.object(p, o, true, at);
        }
        on.map(|o| o.1)
    }
}
pub fn living(o: &Obj) -> bool { o.flags & MF_SHOOTABLE != 0 && o.health > 0 }

mod flatview;
mod third;
