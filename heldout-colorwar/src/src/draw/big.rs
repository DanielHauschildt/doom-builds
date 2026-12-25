//! The picture of 640 × 336 pixels of views 1 to 3, and objects in it.
use super::gfx::Gfx;
use super::look::{paintwork, Coat, Paintwork};
use crate::game::*;

pub const BW: usize = 640;
pub const BH: usize = 336;

pub struct Big {
    pub px: Vec<u8>,
    /// distance from the camera: smaller is nearer
    pub z: Vec<f32>,
    /// height of the floor that a pixel shows, or MAXINT
    pub floor: Vec<i32>,
    /// the living object that a pixel shows
    pub who: Vec<usize>,
}

impl Default for Big {
    fn default() -> Self {
        Big { px: vec![0; BW * BH], z: vec![f32::MAX; BW * BH], floor: vec![MAXINT; BW * BH], who: vec![NONE; BW * BH] }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Show {
    Normal,
    /// every second pixel also where something is in front
    Never,
    /// only every second pixel
    Half,
}

/// One picture of an object, ready to be drawn.
#[derive(Clone, Copy)]
pub struct Look1 {
    pub lump: u32,
    pub flip: bool,
    pub z: i32,
    pub work: Paintwork,
    pub full: bool,
}

/// The pictures of an object as seen from a direction: the object itself, and the flag of one that has surrendered.
pub fn pictures(g: &Game, gfx: &Gfx, o: &Mobj, from: u32) -> Vec<Look1> {
    let work = paintwork(g, o);
    if work == Paintwork::Hidden {
        return vec![];
    }
    let Some(fr) = gfx.frames[o.sprite as usize].get((o.frame & 0x7FFF) as usize) else { return vec![] };
    let rot = if fr.rot { (from.wrapping_sub(o.angle).wrapping_add((ANG90 / 4).wrapping_mul(9)) >> 29) as usize } else { 0 };
    let full = o.frame & 0x8000 != 0;
    let lump = fr.lump[rot];
    let mut v = vec![Look1 { lump, flip: fr.flip[rot], z: o.z, work, full }];
    if o.flags & MF_SURRENDERED != 0 {
        let flag = gfx.flag[((g.leveltime / 9 + o.x / FU) & 3) as usize];
        v.push(Look1 { lump: flag, flip: false, z: o.z + (gfx.sprites[lump as usize].top - 3) * FU, work: Paintwork::Plain, full });
    }
    v
}

impl Big {
    pub fn clear(&mut self) {
        self.px.fill(0);
        self.z.fill(f32::MAX);
        self.floor.fill(MAXINT);
        self.who.fill(NONE);
    }

    /// Draws a picture whose point at the object's x and z is at (cx, cy). `light` None: a shadow.
    #[allow(clippy::too_many_arguments)]
    pub fn sprite(&mut self, gfx: &Gfx, l: &Look1, flags: u32, cx: f32, cy: f32, scale: f32, key: f32, light: Option<usize>, show: Show, who: usize) {
        let p = &gfx.sprites[l.lump as usize];
        let coat = Coat::new(gfx, l.lump, l.work, flags);
        let (left, top) = (cx - p.left as f32 * scale, cy - p.top as f32 * scale);
        let x0 = (left - 0.5).ceil().max(0.0) as i32;
        let x1 = (left + p.w as f32 * scale - 0.5).ceil().min(BW as f32) as i32;
        let y0 = (top - 0.5).ceil().max(0.0) as i32;
        let y1 = (top + p.h as f32 * scale - 0.5).ceil().min(BH as f32) as i32;
        let map = &gfx.colormap[light.unwrap_or(6)];
        for y in y0..y1 {
            let r = (((y as f32 + 0.5 - top) / scale) as i32).clamp(0, p.h - 1);
            for x in x0..x1 {
                let mut c = (((x as f32 + 0.5 - left) / scale) as i32).clamp(0, p.w - 1);
                if l.flip {
                    c = p.w - 1 - c;
                }
                let s = (r * p.w + c) as usize;
                if !p.on[s] {
                    continue;
                }
                let i = y as usize * BW + x as usize;
                let odd = (x + y) & 1 != 0;
                if show == Show::Half && odd {
                    continue;
                }
                if self.z[i] < key && self.floor[i] > l.z && !(show == Show::Never && odd) {
                    continue;
                }
                if light.is_some() {
                    self.px[i] = map[coat.color(p.px[s], p.rank.get(s).copied().unwrap_or(255)) as usize];
                } else {
                    self.px[i] = map[self.px[i] as usize];
                }
                self.z[i] = key;
                self.floor[i] = MAXINT;
                if who != NONE {
                    self.who[i] = who;
                }
            }
        }
    }
}
