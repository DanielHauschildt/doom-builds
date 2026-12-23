//! Rival drivers. They produce the same TicCmds a player would.
use super::*;

#[derive(Clone, Debug, Default)]
pub struct AiState {
    pub stuck: i32,
    pub reverse: i32,
    pub reverse_dir: i8,
    pub item_hold: i32,
    pub start_press: i32,
    pub teleported: i32,
    pub drift_timer: i32,
}

/// Compute the controls for kart `i`.
pub fn think(w: &mut World, i: usize) -> TicCmd {
    let mut cmd = TicCmd::default();
    let tic = w.tic;
    // countdown: rivals try for a rocket start, some too early
    if w.phase == Phase::Countdown {
        let k = &mut w.karts[i];
        let press_at = COUNTDOWN - 8 - ((i as i32 * 7 + w.setup_game as i32) % 13) - if i % 5 == 3 { 40 } else { 0 };
        if w.race_tic >= press_at {
            if k.ai.start_press < 0 {
                k.ai.start_press = w.race_tic;
            }
            cmd.throttle = 1;
        } else {
            k.ai.start_press = -1;
        }
        return cmd;
    }
    let k = w.karts[i].clone();
    let speed = k.fwd_speed();
    // ---- steering target
    let look0 = 72.0 + speed.max(0.0) * 7.0;
    let mut look = look0;
    let ((mut tx, mut ty), mut tele) = w.nav.lookahead(k.x, k.y, look);
    // don't cut corners: shorten the look-ahead until the kart's whole width
    // has a clear path to the target
    for _ in 0..4 {
        if tele || wide_clear(w, k.x, k.y, tx, ty) {
            break;
        }
        look *= 0.6;
        ((tx, ty), tele) = w.nav.lookahead(k.x, k.y, look);
    }
    let look = look0;
    let want = (ty - k.y).atan2(tx - k.x);
    let mut diff = norm_angle(want - k.angle);
    // a farther point tells us whether a long corner is coming
    let ((fx, fy), _) = w.nav.lookahead(k.x, k.y, look * 2.2);
    let far = norm_angle((fy - k.y).atan2(fx - k.x) - k.angle);
    // avoid slicks and karts directly ahead
    let (ca, sa) = (k.angle.cos(), k.angle.sin());
    for m in &w.mobjs {
        if m.kind != MKind::Slick {
            continue;
        }
        let (dx, dy) = (m.x - k.x, m.y - k.y);
        let ahead = dx * ca + dy * sa;
        let side = -dx * sa + dy * ca;
        if ahead > 0.0 && ahead < 160.0 && side.abs() < 36.0 {
            diff += if side > 0.0 { -0.35 } else { 0.35 };
        }
    }
    let steer = (-diff * 3.2).clamp(-1.0, 1.0);
    cmd.steer = (steer * 127.0) as i8;
    cmd.throttle = 1;
    if (diff.abs() > 1.2 && speed > 6.0) || (far.abs() > 1.1 && speed > 11.0 && k.boost == 0) {
        cmd.throttle = 0;
    }
    if diff.abs() > 1.7 && speed > 9.0 {
        cmd.throttle = -1;
    }
    if tele && diff.abs() < 0.6 {
        cmd.throttle = 1;
    }
    // ---- drifting through long corners
    let kk = &mut w.karts[i];
    if kk.drifting != 0 {
        kk.ai.drift_timer += 1;
        let keep = (far * kk.drifting as f64) < -0.25 || kk.ai.drift_timer < 12;
        // keep the drift while the corner continues; let go after tier 1 if it straightens
        if keep && kk.drift_charge < DRIFT_TIER2 + 10 && kk.ai.drift_timer < 120 {
            cmd.buttons |= BT_DRIFT;
            let d = kk.drifting as f64;
            // steer into the drift by how much we still need to turn
            let need = (-diff * d).clamp(-1.0, 1.0);
            cmd.steer = ((d * (0.2 + need)).clamp(-1.0, 1.0) * 127.0) as i8;
        }
    } else {
        kk.ai.drift_timer = 0;
        if speed > 11.0 && far.abs() > 0.55 && diff.abs() > 0.25 && (i + (tic as usize / 70)) % 3 != 0 {
            cmd.buttons |= BT_DRIFT;
        }
    }
    // ---- stuck handling: back up and turn
    if kk.ai.reverse > 0 {
        kk.ai.reverse -= 1;
        cmd.throttle = -1;
        cmd.steer = if kk.ai.reverse_dir > 0 { 127 } else { -127 };
        cmd.buttons &= !BT_DRIFT;
    } else if speed.abs() < 1.5 && k.spin == 0 {
        kk.ai.stuck += 1;
        if kk.ai.stuck > 35 {
            kk.ai.stuck = 0;
            kk.ai.reverse = 25;
            kk.ai.reverse_dir = if diff > 0.0 { 1 } else { -1 };
        }
    } else {
        kk.ai.stuck = 0;
    }
    // ---- items
    if k.item != Item::None {
        kk.ai.item_hold += 1;
        let hold = kk.ai.item_hold;
        // rivals close behind / straight ahead
        let near = |lo: f64, hi: f64, width: f64| {
            w.karts.iter().enumerate().any(|(j, o)| {
                j != i && !o.finished && {
                    let (dx, dy) = (o.x - k.x, o.y - k.y);
                    let a = dx * ca + dy * sa;
                    a > lo && a < hi && (-dx * sa + dy * ca).abs() < width
                }
            })
        };
        let chaser = near(-320.0, -40.0, 48.0);
        let ahead = near(120.0, 420.0, 40.0);
        let mut back = false;
        let fire = match k.item {
            Item::Rocket if k.place == 1 => {
                // the leader defends: a seeker fired backwards flies straight
                back = true;
                hold > 20 && chaser
            }
            Item::Slick if ahead && !chaser && hold > 15 => {
                // lob the slick forward onto the line of the kart ahead
                back = true;
                true
            }
            Item::Rocket => hold > 20 && k.place > 1,
            Item::Turbo => hold > 10 && diff.abs() < 0.15 && speed > 7.0,
            Item::Slick => {
                // someone close behind?
                let behind = w.karts.iter().enumerate().any(|(j, o)| {
                    j != i && {
                        let (dx, dy) = (o.x - k.x, o.y - k.y);
                        let a = dx * ca + dy * sa;
                        a < -20.0 && a > -300.0 && (-dx * sa + dy * ca).abs() < 60.0
                    }
                });
                (hold > 15 && behind) || hold > 35 * 12
            }
            Item::Plasma => {
                let front = w.karts.iter().enumerate().any(|(j, o)| {
                    j != i && {
                        let (dx, dy) = (o.x - k.x, o.y - k.y);
                        let a = dx * ca + dy * sa;
                        a > 30.0 && a < 700.0 && (-dx * sa + dy * ca).abs() < a * 0.12 + 12.0
                    }
                });
                (front && w.line_clear(k.x, k.y, k.x + ca * 300.0, k.y + sa * 300.0)) || hold > 35 * 15
            }
            Item::None => false,
        };
        if fire {
            cmd.buttons |= BT_FIRE;
            if back {
                cmd.buttons |= BT_LOOKBACK;
            }
        }
    }
    cmd
}

/// Is the straight path from (x,y) to (tx,ty) clear of walls for a kart's width?
fn wide_clear(w: &World, x: f64, y: f64, tx: f64, ty: f64) -> bool {
    let (dx, dy) = (tx - x, ty - y);
    let len = dx.hypot(dy).max(1e-6);
    let (nx, ny) = (-dy / len * (KART_RADIUS - 4.0), dx / len * (KART_RADIUS - 4.0));
    w.line_clear(x, y, tx, ty) && w.line_clear(x + nx, y + ny, tx + nx, ty + ny) && w.line_clear(x - nx, y - ny, tx - nx, ty - ny)
}
