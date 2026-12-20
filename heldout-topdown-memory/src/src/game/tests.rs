//! Checks of the variant's game rules (VARIANT §2 and §4) on a real level of freedoom2.wad.
//! The IWAD is looked up in $DOOM_IWAD_DIR, else ~/spec/iwads; the tests are skipped when it is missing.

use super::*;
use crate::wad::Wad;
use std::rc::Rc;

fn level() -> Option<Game> {
    let dir = std::env::var("DOOM_IWAD_DIR").unwrap_or_else(|_| format!("{}/spec/iwads", std::env::var("HOME").unwrap_or_default()));
    let wad = Wad::load(&format!("{}/freedoom2.wad", dir)).ok()?;
    let mut g = Game::new(Rc::new(wad), GameMode::Commercial);
    g.nomonsters = true;
    g.init_new(Skill::Medium, 1, 1).unwrap();
    Some(g)
}

fn player(g: &Game) -> MobjId {
    g.players[0].mo.unwrap()
}

fn tic(g: &mut Game, cmd: TicCmd) {
    g.players[0].cmd = cmd;
    g.p_ticker();
    g.gametic += 1;
}

fn select(g: &mut Game, w: usize) {
    g.players[0].weaponowned[w] = true;
    g.players[0].ammo = [200, 50, 300, 50];
    g.players[0].readyweapon = w;
    g.players[0].pendingweapon = WP_NOCHANGE;
    let st = g.info.weapons[w].readystate;
    g.set_psprite(0, PS_WEAPON, st);
}

#[test]
fn movement_is_absolute() {
    let Some(mut g) = level() else { return };
    let mo = player(&g);
    assert_eq!(g.mo(mo).state, S_PLAY);
    tic(&mut g, TicCmd { north: -25, east: 50, facing: 12345, ..Default::default() });
    let m = g.mo(mo);
    assert_eq!(m.angle, 12345u32 << 16);
    // momentum after the move and one friction step (0xe800/0x10000)
    assert_eq!(m.momx, fixed_mul(50 * 2048, 0xe800));
    assert_eq!(m.momy, fixed_mul(-25 * 2048, 0xe800));
    assert!(m.state >= S_PLAY_RUN1 && m.state <= S_PLAY_RUN1 + 3);
}

#[test]
fn any_values_allowed() {
    let Some(mut g) = level() else { return };
    let mo = player(&g);
    // -128 north, 127 east: plain additions, no limit; the wall stops the body but the angle is the facing
    tic(&mut g, TicCmd { north: -128, east: 127, facing: 65535, ..Default::default() });
    assert_eq!(g.mo(mo).angle, 65535u32 << 16);
}

#[test]
fn in_the_air_no_push_but_run_state() {
    let Some(mut g) = level() else { return };
    let mo = player(&g);
    let fz = g.mo(mo).floorz;
    g.mo_mut(mo).z = fz + 64 * FRACUNIT;
    tic(&mut g, TicCmd { north: 25, east: 0, facing: 100, ..Default::default() });
    let m = g.mo(mo);
    assert_eq!(m.momx, 0);
    assert_eq!(m.momy, 0);
    assert_eq!(m.angle, 100u32 << 16);
    assert_eq!(m.state, S_PLAY_RUN1);
}

#[test]
fn reaction_time_keeps_angle() {
    let Some(mut g) = level() else { return };
    let mo = player(&g);
    g.mo_mut(mo).reactiontime = 5;
    let a = g.mo(mo).angle;
    tic(&mut g, TicCmd { north: 25, east: 25, facing: 30000, ..Default::default() });
    assert_eq!(g.mo(mo).angle, a);
    assert_eq!(g.mo(mo).momx, 0);
}

#[test]
fn chainsaw_pull() {
    let Some(mut g) = level() else { return };
    let mo = player(&g);
    g.mo_mut(mo).angle = ANG45;
    g.mo_mut(mo).flags |= MF_JUSTATTACKED;
    tic(&mut g, TicCmd { north: 25, east: -25, facing: 0, ..Default::default() });
    let m = g.mo(mo);
    assert_eq!(m.angle, ANG45, "the pull keeps the angle");
    let push = fixed_mul(100 * 2048, finecosine(fine(ANG45)));
    assert_eq!(m.momx, fixed_mul(push, 0xe800));
    assert_eq!(g.players[0].cmd.north, 0);
    assert_eq!(g.players[0].cmd.east, 0);
    assert_eq!(m.state, S_PLAY, "north and east are 0 after the pull");
}

/// A zombieman 300 units east and `side` units north of the player.
fn zombie(g: &mut Game, side: i32) -> MobjId {
    let mo = player(g);
    let (x, y) = (g.mo(mo).x, g.mo(mo).y);
    g.spawn_mobj(x + 300 * FRACUNIT, y + side * FRACUNIT, ONFLOORZ, MT_POSSESSED)
}

fn fire(g: &mut Game, facing: u16, tics: usize) {
    for _ in 0..tics {
        tic(g, TicCmd { facing, buttons: BT_ATTACK, ..Default::default() });
    }
}

/// Holds fire until the pistol's first (accurate) shot is out, then lets go.
fn first_shot(g: &mut Game) {
    let a = g.players[0].ammo[0];
    for _ in 0..30 {
        tic(g, TicCmd { facing: 0, buttons: BT_ATTACK, ..Default::default() });
        if g.players[0].ammo[0] != a {
            break;
        }
    }
    assert_eq!(g.players[0].ammo[0], a - 1);
    for _ in 0..10 {
        tic(g, TicCmd { facing: 0, ..Default::default() });
    }
}

#[test]
fn bullets_aim_only_straight_ahead() {
    // 30 units to the side at 300: the straight aim misses (radius 20), the original's
    // second aim at +5.625 degrees would hit.
    let Some(mut g) = level() else { return };
    let z = zombie(&mut g, 30);
    select(&mut g, WP_PISTOL);
    first_shot(&mut g);
    assert_eq!(g.mo(z).health, g.info.mobjinfo[MT_POSSESSED].spawnhealth);
    // straight ahead it is hit
    let Some(mut g) = level() else { return };
    let z = zombie(&mut g, 5);
    select(&mut g, WP_PISTOL);
    first_shot(&mut g);
    assert!(g.mo(z).health < g.info.mobjinfo[MT_POSSESSED].spawnhealth);
}

#[test]
fn missiles_fly_along_the_angle() {
    for (side, hit) in [(30, false), (0, true)] {
        let Some(mut g) = level() else { return };
        let _z = zombie(&mut g, side);
        select(&mut g, WP_MISSILE);
        let before = g.mobjs.len();
        fire(&mut g, 0, 12);
        let rocket = g.mobjs[before..].iter().find(|m| m.kind == MT_ROCKET).expect("a rocket");
        assert_eq!(rocket.angle, 0);
        let speed = g.info.mobjinfo[MT_ROCKET].speed;
        assert_eq!(rocket.momy, fixed_mul(speed, finesine(0)), "no turn towards the side target");
        if !hit {
            assert_eq!(rocket.momz, 0, "slope 0 when the aim finds nothing");
        }
    }
}

#[test]
fn fist_still_turns_to_target() {
    // the fist's melee aim is unchanged: it turns the body to a target in reach
    let Some(mut g) = level() else { return };
    let mo = player(&g);
    let (x, y) = (g.mo(mo).x, g.mo(mo).y);
    let z = g.spawn_mobj(x + 40 * FRACUNIT, y + 20 * FRACUNIT, ONFLOORZ, MT_POSSESSED);
    select(&mut g, WP_FIST);
    // the angle is checked right after the punch, before the next command sets it again
    let mut turned = false;
    for _ in 0..20 {
        g.players[0].cmd = TicCmd { facing: 0, buttons: BT_ATTACK, ..Default::default() };
        g.p_ticker();
        if g.mo(mo).angle != 0 {
            turned = true;
            let to = point_to_angle2(x, y, g.mo(z).x, g.mo(z).y);
            assert_eq!(g.mo(mo).angle, to);
            break;
        }
    }
    assert!(turned, "punch turned the body to its target");
}
