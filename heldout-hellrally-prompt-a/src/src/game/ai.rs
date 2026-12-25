//! Monster drivers: follow the course flow field, drift through corners,
//! use power-pack items, and get unstuck.

use super::kart::*;
use super::world::World;
use super::{TicCmd, BT_DRIFT, BT_FIRE};
use crate::fixed::*;

pub fn ai_cmd(race: &mut Race, w: &World, k: usize) -> TicCmd {
    let mut cmd = TicCmd::default();
    let id = race.karts[k].mobj;
    if !w.alive(id) {
        return cmd;
    }
    let m = w.m(id);
    let (x, y, a) = (m.x, m.y, m.angle);
    let vf = fixed_mul(m.momx, fine_cosine(a)) + fixed_mul(m.momy, fine_sine(a));
    let speed_units = (vf >> FRACBITS).max(0) as usize;
    if race.phase == Phase::Countdown {
        // most monsters try for the rocket start; some jump the gun
        let r = (k as i32 * 13 + race.skill * 7) % 10;
        if race.tic >= COUNTDOWN_TICS - 12 && r < 4 + race.skill {
            cmd.throttle = 100;
        }
        if r == 9 && race.tic > 30 {
            cmd.throttle = 100;
        }
        return cmd;
    }
    // target: the farthest point along the course that the kart can see
    // with its full width (so it doesn't cut corners into walls)
    let path = race.nav.path_ahead(x, y, 10 + speed_units * 2);
    let (zlo, zhi) = (m.z + 10 * FRACUNIT, m.z + 30 * FRACUNIT);
    let mut target = None;
    let mut i = path.len();
    while i > 1 {
        i -= 1;
        let (px, py) = race.nav.center(path[i]);
        let dx = (px - x) as f64;
        let dy = (py - y) as f64;
        let l = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ox, oy) = ((-dy / l * 13.0 * 65536.0) as Fixed, (dx / l * 13.0 * 65536.0) as Fixed);
        if !w.segment_blocked(x + ox, y + oy, px + ox, py + oy, zlo, zhi) && !w.segment_blocked(x - ox, y - oy, px - ox, py - oy, zlo, zhi) {
            target = Some((px, py));
            break;
        }
    }
    let (tx, ty) = match target {
        Some(t) => t,
        None => match path.get(1).or(path.first()) {
            Some(&c) => race.nav.center(c),
            None => (x + 64 * fine_cosine(a), y + 64 * fine_sine(a)),
        },
    };
    let want = point_to_angle(tx - x, ty - y);
    let diff = angle_diff(a, want); // positive = target is to the left
    let diff_deg = (diff as f64 / ANG1 as f64) as i32;
    let spin = race.karts[k].spin;
    let ai = &mut race.karts[k].ai;
    // stuck handling: reverse out
    if ai.reverse > 0 {
        ai.reverse -= 1;
        cmd.throttle = -100;
        cmd.steer = if diff_deg > 0 { -127 } else { 127 };
        return cmd;
    }
    if vf.abs() < FRACUNIT * 3 / 2 && spin == 0 {
        ai.stuck += 1;
        if ai.stuck > 30 {
            ai.stuck = 0;
            ai.reverse = 25;
        }
    } else {
        ai.stuck = 0;
    }
    // steering
    let steer = (diff_deg * 127 / 25).clamp(-127, 127);
    cmd.steer = steer as i8;
    cmd.throttle = 100;
    if diff_deg.abs() > 75 && vf > 7 * FRACUNIT {
        cmd.throttle = 0;
    }
    if diff_deg.abs() > 115 && vf > 4 * FRACUNIT {
        cmd.throttle = -60;
    }
    // drifting through bends
    let kk = &race.karts[k];
    if kk.drift != 0 {
        let into = diff_deg * kk.drift;
        // hold the drift while the corner continues, then release for the boost
        if into > 6 && kk.drift_charge < 200 {
            cmd.buttons |= BT_DRIFT;
            cmd.steer = (kk.drift * (60 + into.min(40) * 2)).clamp(-127, 127) as i8;
        }
    } else if diff_deg.abs() > 30 && diff_deg.abs() < 100 && vf >= DRIFT_MIN_SPEED + FRACUNIT && race.skill >= 1 {
        cmd.buttons |= BT_DRIFT;
    }
    // items
    let place = kk.place;
    let item = kk.item;
    let kz = w.m(kk.mobj).z;
    let mut fire = false;
    let ai = &mut race.karts[k].ai;
    if item != Item::None {
        ai.hold_item += 1;
        let hold = ai.hold_item;
        match item {
            Item::Rocket => {
                // fire at the racer ahead after holding it for a moment
                // (not straight into a wall)
                let (fx, fy) = (x + 96 * fine_cosine(a), y + 96 * fine_sine(a));
                let clear = !w.segment_blocked(x, y, fx, fy, kz + 8 * FRACUNIT, kz + 28 * FRACUNIT);
                if place > 0 && clear && hold > 35 + (k as i32 * 11) % 50 {
                    fire = true;
                }
            }
            Item::Plasma => {
                // fire when a kart is in front within ~30 degrees and 900 units
                for (j, o) in race.karts.iter().enumerate() {
                    if j == k {
                        continue;
                    }
                    let om = w.m(o.mobj);
                    let d = approx_dist(om.x - x, om.y - y);
                    if d < 900 * FRACUNIT {
                        let ang = point_to_angle(om.x - x, om.y - y);
                        if angle_diff(a, ang).unsigned_abs() < ANG1 * 15 {
                            fire = true;
                        }
                    }
                }
                if hold > 350 {
                    fire = true;
                }
            }
            Item::Slick => {
                // drop when someone is close behind, or after a while
                for (j, o) in race.karts.iter().enumerate() {
                    if j == k {
                        continue;
                    }
                    if o.place == place + 1 && (o.progress - race.karts[k].progress).abs() < 400.0 {
                        fire = true;
                    }
                }
                if hold > 175 {
                    fire = true;
                }
            }
            Item::Turbo => {
                if diff_deg.abs() < 10 {
                    fire = true;
                }
            }
            Item::None => {}
        }
        if fire {
            race.karts[k].ai.hold_item = 0;
        }
    }
    if fire && race.tic % 2 == 0 {
        cmd.buttons |= BT_FIRE;
    }
    cmd
}

/// Rubber band: monsters far behind the player go a little faster, far ahead a little slower.
pub fn rubber_band(race: &mut Race) {
    let base = AI_SKILL_SPEED[race.skill.clamp(0, 4) as usize];
    let pp = race.karts[0].progress;
    for k in 1..race.karts.len() {
        let d = race.karts[k].progress - pp;
        let adj = if d < -1500.0 {
            6
        } else if d < -600.0 {
            3
        } else if d > 1500.0 {
            -6
        } else if d > 600.0 {
            -3
        } else {
            0
        };
        race.karts[k].top_mult = base - (k as i32 % 3) + adj;
    }
}
