//! Objects of view 1: chapter 09 §8 and §12 with the rules of views §2/§3 and VARIANT §7.
use super::world::{to_view, World, NOFLOOR};
use super::{scale_light, Cam, CENTERX, CENTERY, FOCAL, VH, VW};
use crate::assets::{Assets, Patch};
use crate::fixed::*;
use crate::game::defs::*;
use crate::game::{Game, Thinker};
use crate::wad::Wad;
use std::rc::Rc;

const UNIT: f64 = 65536.0;

#[derive(Clone, Copy, PartialEq)]
enum Pass {
    Normal,
    Hidden,
}

struct Vis {
    depth: f64,
    left: f64,
    scale: f64,
    ytop: f64,
    x1: i32,
    x2: i32,
    patch: Rc<Patch>,
    flip: bool,
    shadow: bool,
    cmap: usize,
    trans: i32,
    tag: i16,
    body: bool,
    checker: bool,
}

/// The state whose picture a racer shows (VARIANT §7).
fn racer_state(game: &Game, m: &Mobj, r: usize) -> Option<usize> {
    let rc = game.race.racers.get(r)?;
    let info = game.info.mobjinfo.get(m.ty)?;
    let lt = game.leveltime;
    if rc.spin > 0 && info.painstate > 0 {
        return Some(info.painstate as usize);
    }
    if rc.last_fire > 0 && lt >= rc.last_fire && lt - rc.last_fire < 8 {
        if info.missilestate > 0 {
            return Some(info.missilestate as usize);
        }
        if info.meleestate > 0 {
            return Some(info.meleestate as usize);
        }
    }
    let f = game.racer_f(rc.mo);
    if iabs(f) < FRACUNIT || info.seestate <= 0 {
        return Some(info.spawnstate.max(0) as usize);
    }
    // the loop that begins at the see-state
    let see = info.seestate as usize;
    let mut loopst = [0usize; 32];
    let mut n = 0;
    let mut s = see;
    loop {
        if s == 0 || s >= game.info.states.len() || n >= 32 {
            break;
        }
        if loopst[..n].contains(&s) {
            break;
        }
        loopst[n] = s;
        n += 1;
        s = game.info.states[s].next.max(0) as usize;
        if s == see {
            break;
        }
    }
    if n == 0 {
        return Some(see);
    }
    Some(loopst[((lt.max(0) / 2) as usize) % n])
}

#[allow(clippy::too_many_arguments)]
fn project(
    cam: &Cam,
    wad: &Wad,
    assets: &Assets,
    x: f64,
    y: f64,
    z: f64,
    lump: usize,
    flip: bool,
) -> Option<(f64, f64, f64, f64, i32, i32, Rc<Patch>)> {
    let (d, l) = to_view(cam, x, y);
    if d < 4.0 {
        return None;
    }
    let scale = FOCAL / d;
    let patch = assets.patch(wad, lump);
    if patch.width <= 0 {
        return None;
    }
    let left = CENTERX + (-l - patch.leftoffset as f64) * scale;
    let right = left + patch.width as f64 * scale;
    let x1 = ((left - 0.5).ceil()).max(0.0);
    let x2 = ((right - 0.5).ceil()).min(VW as f64);
    if x1 >= x2 {
        return None;
    }
    let ytop = CENTERY - (z + patch.topoffset as f64 - cam.z) * scale;
    if ytop > VH as f64 + 1.0 {
        return None;
    }
    let _ = flip;
    Some((d, left, scale, ytop, x1 as i32, x2 as i32, patch))
}

pub fn draw_sprites(w: &mut World, game: &Game, assets: &Assets, wad: &Wad, cam: &Cam, fb: &mut [u8]) {
    let mut list: Vec<Vis> = Vec::new();
    for th in game.thinkers.iter() {
        let id = match th {
            Thinker::Mobj(id) => *id,
            _ => continue,
        };
        let m = match game.mobjs.get(id as usize) {
            Some(m) => m,
            None => continue,
        };
        if m.removed || m.resting || m.flags & MF_NOSECTOR != 0 {
            continue;
        }
        let body = id == cam.body;
        let mut checker = false;
        if body {
            let dx = m.x as f64 / UNIT - cam.x;
            let dy = m.y as f64 / UNIT - cam.y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 24.0 {
                continue;
            }
            checker = dist < 48.0;
        }
        let (mut sprite, mut frame) = (m.sprite, m.frame);
        let mut shield = false;
        if let Some(r) = m.racer {
            if let Some(s) = racer_state(game, m, r) {
                if let Some(st) = game.info.states.get(s) {
                    sprite = st.sprite;
                    frame = st.frame;
                }
            }
            shield = game.race.racers.get(r).map(|rc| rc.shield > 0).unwrap_or(false);
        }
        let sd = match assets.sprites.get(sprite.max(0) as usize) {
            Some(s) => s,
            None => continue,
        };
        let sf = match sd.frames.get((frame & 0x7fff) as usize) {
            Some(f) => f,
            None => continue,
        };
        let mx = m.x as f64 / UNIT;
        let my = m.y as f64 / UNIT;
        let (lump, flip) = if sf.rotate {
            // the angle from the camera to the object
            let ang = point_to_angle2(cam.fx, cam.fy, m.x, m.y);
            let rot = (ang.wrapping_sub(m.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sf.lump[rot], sf.flip[rot])
        } else {
            (sf.lump[0], sf.flip[0])
        };
        if lump < 0 {
            continue;
        }
        let (d, left, scale, ytop, x1, x2, patch) =
            match project(cam, wad, assets, mx, my, m.z as f64 / UNIT, lump as usize, flip) {
                Some(v) => v,
                None => continue,
            };
        let sec = &game.sectors[game.subsectors[m.subsector.min(game.subsectors.len() - 1)].sector];
        let q = ((sec.lightlevel >> 4) + cam.extralight).clamp(0, 15);
        let cmap = if shield {
            32
        } else if cam.fixedcolormap != 0 {
            cam.fixedcolormap as usize
        } else if frame & 0x8000 != 0 {
            0
        } else {
            scale_light(q, d)
        };
        list.push(Vis {
            depth: d,
            left,
            scale,
            ytop,
            x1,
            x2,
            patch,
            flip,
            shadow: m.flags & MF_SHADOW != 0,
            cmap,
            trans: (m.flags & MF_TRANSLATION) >> MF_TRANSSHIFT,
            tag: (m.floorz >> 16).clamp(-32767, 32767) as i16,
            body,
            checker,
        });
    }
    // drift sparks at the rear of drifting racers, every 4 tics
    if game.leveltime % 4 == 0 {
        for rc in game.race.racers.iter() {
            if !rc.drifting || rc.charge < 35 || rc.mo == NONE {
                continue;
            }
            let m = match game.mobjs.get(rc.mo as usize) {
                Some(m) if !m.removed => m,
                _ => continue,
            };
            let name = if rc.charge >= 80 { "BAL1A0" } else { "PUFFA0" };
            let lump = match wad.check_num(name) {
                Some(l) => l,
                None => continue,
            };
            let r = m.radius as f64 / UNIT;
            let a = m.angle as f64 * (std::f64::consts::PI * 2.0 / 4294967296.0);
            let x = m.x as f64 / UNIT - a.cos() * r;
            let y = m.y as f64 / UNIT - a.sin() * r;
            if let Some((d, left, scale, ytop, x1, x2, patch)) =
                project(cam, wad, assets, x, y, m.z as f64 / UNIT + 8.0, lump, false)
            {
                let cmap = if cam.fixedcolormap != 0 { cam.fixedcolormap as usize } else { 0 };
                list.push(Vis {
                    depth: d,
                    left,
                    scale,
                    ytop,
                    x1,
                    x2,
                    patch,
                    flip: false,
                    shadow: false,
                    cmap,
                    trans: 0,
                    tag: (m.floorz >> 16).clamp(-32767, 32767) as i16,
                    body: false,
                    checker: false,
                });
            }
        }
    }
    // far to near
    list.sort_by(|a, b| b.depth.partial_cmp(&a.depth).unwrap_or(std::cmp::Ordering::Equal));
    for v in list.iter() {
        draw_vis(w, fb, assets, v, Pass::Normal);
    }
    // the player is never lost: hidden parts of the body as a chess board
    for v in list.iter() {
        if v.body {
            draw_vis(w, fb, assets, v, Pass::Hidden);
        }
    }
}

fn draw_vis(w: &mut World, fb: &mut [u8], assets: &Assets, v: &Vis, pass: Pass) {
    let patch = &v.patch;
    let width = patch.width;
    let inv = 1.0 / v.scale;
    let df = v.depth as f32;
    let cmap = &assets.colormaps[v.cmap * 256..v.cmap * 256 + 256];
    let shadowmap = &assets.colormaps[6 * 256..7 * 256];
    let tbase: u8 = match v.trans {
        1 => 0x60,
        2 => 0x40,
        3 => 0x20,
        _ => 0x70,
    };
    for x in v.x1..v.x2 {
        let mut tc = ((x as f64 + 0.5 - v.left) * inv).floor() as i32;
        tc = tc.clamp(0, width - 1);
        if v.flip {
            tc = width - 1 - tc;
        }
        let col = match patch.columns.get(tc as usize) {
            Some(c) => c,
            None => continue,
        };
        for (top, pixels) in col.iter() {
            let n = pixels.len() as i32;
            if n == 0 {
                continue;
            }
            let ya = v.ytop + *top as f64 * v.scale;
            let yb = ya + n as f64 * v.scale;
            let y0 = ((ya - 0.5).ceil()).max(0.0) as i32;
            let y1 = (((yb - 0.5).ceil()) - 1.0).min(VH as f64 - 1.0) as i32;
            if y0 > y1 {
                continue;
            }
            for y in y0..=y1 {
                let checker = (x + y) & 1 == 0;
                if v.checker && !checker {
                    continue;
                }
                let i = y as usize * VW + x as usize;
                let visible = df < w.depth[i] || (w.ftag[i] != NOFLOOR && w.ftag[i] == v.tag);
                match pass {
                    Pass::Normal => {
                        if !visible {
                            continue;
                        }
                    }
                    Pass::Hidden => {
                        if visible || !checker || !(w.depth[i] < df) {
                            continue;
                        }
                    }
                }
                if v.shadow {
                    fb[i] = shadowmap[fb[i] as usize];
                    continue;
                }
                let r = (((y as f64 + 0.5 - ya) * inv).floor() as i32).clamp(0, n - 1);
                let mut c = pixels[r as usize];
                if v.trans != 0 && (0x70..=0x7f).contains(&c) {
                    c = tbase + (c - 0x70);
                }
                fb[i] = cmap[c as usize];
                if pass == Pass::Normal {
                    w.depth[i] = df;
                    w.ftag[i] = NOFLOOR;
                }
            }
        }
    }
}
