//! Checks of the variant rules (VARIANT §1–4) on the real game.
use super::data::{mt, st};
use super::defs::*;
use super::fixed::*;
use super::flow::Args;
use super::{Event, Game};

fn game(extra: &[&str]) -> Game {
    let home = std::env::var("HOME").unwrap();
    let mut a = vec!["-iwad".to_string(), format!("{}/spec/iwads/freedoom2.wad", home), "-nodraw".into()];
    a.extend(extra.iter().map(|s| s.to_string()));
    let mut g = Game::new(&Args::new(a).unwrap()).unwrap();
    g.run_tic(TicCmd::default());
    g
}

fn press(g: &mut Game, k: i32) {
    g.responder(Event::KeyDown(k));
}
fn release(g: &mut Game, k: i32) {
    g.responder(Event::KeyUp(k));
}

#[test]
fn command_speeds_and_facing() {
    let mut g = game(&["-warp", "1", "-nomonsters"]);
    let c = g.cfg.clone();
    // one direction walking / running
    press(&mut g, c.key_up);
    let cmd = g.build_ticcmd(0);
    assert_eq!((cmd.north, cmd.east, cmd.facing), (25, 0, 16384));
    press(&mut g, c.key_speed);
    assert_eq!(g.build_ticcmd(0).north, 50);
    // two directions
    press(&mut g, c.key_right);
    let cmd = g.build_ticcmd(0);
    assert_eq!((cmd.north, cmd.east, cmd.facing), (35, 35, 8192));
    release(&mut g, c.key_speed);
    let cmd = g.build_ticcmd(0);
    assert_eq!((cmd.north, cmd.east), (18, 18));
    // aiming keys win over the movement direction
    press(&mut g, c.key_aimleft);
    press(&mut g, c.key_aimdown);
    assert_eq!(g.build_ticcmd(0).facing, 40960);
    release(&mut g, c.key_aimleft);
    release(&mut g, c.key_aimdown);
    // the facing stays after the aiming keys are released while strafe holds
    press(&mut g, c.key_strafe);
    assert_eq!(g.build_ticcmd(0).facing, 40960);
    release(&mut g, c.key_strafe);
    assert_eq!(g.build_ticcmd(0).facing, 8192);
    // south-west
    release(&mut g, c.key_up);
    release(&mut g, c.key_right);
    press(&mut g, c.key_down);
    press(&mut g, c.key_strafeleft);
    let cmd = g.build_ticcmd(0);
    assert_eq!((cmd.north, cmd.east, cmd.facing), (-18, -18, 40960));
    release(&mut g, c.key_down);
    release(&mut g, c.key_strafeleft);
    // nothing held: stays
    assert_eq!(g.build_ticcmd(0).facing, 40960);
}

#[test]
fn turbo_scales_and_limits() {
    let mut g = game(&["-warp", "1", "-nomonsters", "-turbo", "150"]);
    let c = g.cfg.clone();
    press(&mut g, c.key_up);
    assert_eq!(g.build_ticcmd(0).north, 37);
    press(&mut g, c.key_speed);
    assert_eq!(g.build_ticcmd(0).north, 75);
    press(&mut g, c.key_left);
    let cmd = g.build_ticcmd(0);
    assert_eq!((cmd.north, cmd.east), (52, -52));
}

#[test]
fn mouse_aims_until_aim_key() {
    let mut g = game(&["-warp", "1", "-nomonsters"]);
    let c = g.cfg.clone();
    assert!(!g.input.mouse_aims);
    // pointer 100 pixels right of the body: east
    g.responder(Event::Mouse { buttons: 0, dx: 100, dy: 0 });
    assert!(g.input.mouse_aims);
    g.input.pointer_row = 168;
    g.input.pointer_obj = None;
    assert_eq!(g.build_ticcmd(0).facing, 0);
    // straight up (north)
    g.input.pointer_col = 320;
    g.input.pointer_row = 68;
    // chapter 02 §5 angle, rounded down
    let north = g.build_ticcmd(0).facing;
    assert!(north == 16383 || north == 16384);
    // within 16 units (k = 1/2: 8 pixels = 16 units is not less): 7 pixels stays
    g.input.pointer_col = 327;
    g.input.pointer_row = 168;
    assert_eq!(g.build_ticcmd(0).facing, north);
    // movement doesn't turn while the mouse aims
    press(&mut g, c.key_down);
    assert_eq!(g.build_ticcmd(0).facing, north);
    // an aiming key stops the mouse
    press(&mut g, c.key_aimright);
    assert!(!g.input.mouse_aims);
    assert_eq!(g.build_ticcmd(0).facing, 0);
    release(&mut g, c.key_aimright);
    assert_eq!(g.build_ticcmd(0).facing, 49152);
}

#[test]
fn body_moves_by_command() {
    let mut g = game(&["-warp", "1", "-nomonsters"]);
    let mo = g.players[0].mo.unwrap();
    // wanted facing starts as the body's angle
    assert_eq!(g.input.wanted_facing as u32, g.mobjs[mo].angle >> 16);
    let (x0, y0) = (g.mobjs[mo].x, g.mobjs[mo].y);
    let mut cmd = TicCmd::default();
    cmd.north = -18;
    cmd.east = 18;
    cmd.facing = 12345;
    g.run_tic(cmd);
    let m = &g.mobjs[mo];
    assert_eq!(m.angle, 12345u32 << 16);
    assert_eq!(m.x - x0, 18 * 2048);
    assert_eq!(m.y - y0, -18 * 2048);
    assert_eq!(m.momx, fixed_mul(18 * 2048, 0xE800));
    assert_eq!(m.state, st::PLAYER_CHASE_1);
}

#[test]
fn chainsaw_pull() {
    let mut g = game(&["-warp", "1", "-nomonsters"]);
    let mo = g.players[0].mo.unwrap();
    let a0 = g.mobjs[mo].angle;
    g.mobjs[mo].flags |= MF_JUSTATTACKED;
    let (x0, y0) = (g.mobjs[mo].x, g.mobjs[mo].y);
    let mut cmd = TicCmd::default();
    cmd.north = 25;
    cmd.facing = 0x4000u16.wrapping_add((a0 >> 16) as u16);
    g.run_tic(cmd);
    let m = &g.mobjs[mo];
    assert_eq!(m.angle, a0, "the pull doesn't turn");
    assert_eq!(m.state, st::PLAYER, "north 0 and east 0: no state change");
    assert_eq!(m.x - x0, fixed_mul(100 * 2048, cos_a(a0)));
    assert_eq!(m.y - y0, fixed_mul(100 * 2048, sin_a(a0)));
}

#[test]
fn bullets_aim_only_straight_ahead() {
    let mut g = game(&["-warp", "1", "-nomonsters"]);
    let mo = g.players[0].mo.unwrap();
    let (x, y) = (g.mobjs[mo].x, g.mobjs[mo].y);
    let a = g.mobjs[mo].angle;
    // a monster 200 units ahead, 4.5° to the left: outside a straight trace, inside the classic second aim
    let off = a.wrapping_add(ANG45 / 10);
    let tx = x.wrapping_add(fixed_mul(200 * FRACUNIT, cos_a(off)));
    let ty = y.wrapping_add(fixed_mul(200 * FRACUNIT, sin_a(off)));
    let t = g.spawn_mobj(tx, ty, ONFLOORZ, mt::ZOMBIEMAN);
    // straight trace misses: slope 0 and no target
    g.mobjs[t].radius = 4 * FRACUNIT;
    let s = g.bullet_slope(mo);
    assert_eq!(s, 0);
    assert!(g.tm.linetarget.is_none());
    g.classic = true;
    let _ = g.bullet_slope(mo);
    assert_eq!(g.tm.linetarget, Some(t), "the base rule would find it at +5.625°");
    g.classic = false;
    // straight ahead it is found
    g.mobjs[t].radius = 20 * FRACUNIT;
    g.unset_thing_position(t);
    g.mobjs[t].x = x.wrapping_add(fixed_mul(200 * FRACUNIT, cos_a(a)));
    g.mobjs[t].y = y.wrapping_add(fixed_mul(200 * FRACUNIT, sin_a(a)));
    g.set_thing_position(t);
    let _ = g.bullet_slope(mo);
    assert_eq!(g.tm.linetarget, Some(t));
}
