//! Tests of the stealth rules (VARIANT §1-§7) on Freedoom 2 MAP01.
use crate::fixed::*;
use crate::game::types::*;
use crate::game::*;
use crate::tables::*;
use std::sync::Arc;

const IWAD: &str = concat!(env!("HOME"), "/spec/iwads/freedoom2.wad");

fn new_game() -> Option<Game> {
    if !std::path::Path::new(IWAD).exists() { return None; }
    let mut w = crate::wad::Wad::new();
    w.add_file(IWAD).unwrap();
    let assets = crate::assets::Assets::load(&w);
    let mut g = Game::new(Arc::new(w), Arc::new(assets), Edition::Commercial, GameVersion::V1_9);
    g.init_picture_specials();
    g.opts.nomonsters = true;
    g.init_new(2, 1, 1);
    Some(g)
}

fn body(g: &Game) -> MobjId { g.players[0].mo.unwrap() }

/// Put an object at (x, y) (whole units), on the floor, facing `deg`.
fn place(g: &mut Game, id: MobjId, x: i32, y: i32, deg: u32) {
    g.unset_thing_position(id);
    { let m = g.mo_mut(id); m.x = x << 16; m.y = y << 16; m.angle = ((deg as u64) << 32).wrapping_div(360) as u32; }
    g.set_thing_position(id);
    let ss = g.mo(id).subsector; let s = g.map().subsectors[ss].sector;
    let (f, c) = (g.map().sectors[s].floorheight, g.map().sectors[s].ceilingheight);
    let m = g.mo_mut(id); m.z = f; m.floorz = f; m.ceilingz = c;
}
fn spawn(g: &mut Game, typ: usize, x: i32, y: i32, deg: u32) -> MobjId {
    let id = g.spawn_mobj(x << 16, y << 16, crate::game::mobj::ONFLOORZ, typ);
    place(g, id, x, y, deg);
    id
}
fn sector_of(g: &Game, id: MobjId) -> usize { g.map().subsectors[g.mo(id).subsector].sector }
fn set_light(g: &mut Game, id: MobjId, l: i16) { let s = sector_of(g, id); g.map_mut().sectors[s].lightlevel = l; }

// Player start of MAP01 is (-192,-192) in a room (sector 0); the room is at least 256 units wide around it.
const PX: i32 = -192; const PY: i32 = -192;

#[test]
fn visibility_formula_and_table() {
    let Some(mut g) = new_game() else { return };
    let b = body(&g);
    for (light, still, moving) in [(0, 0, 96), (47, 0, 96 * 3), (96, 384, 672), (160, 768, 1056), (255, 1248, 1536), (300, 1248, 1536)] {
        set_light(&mut g, b, light);
        g.players[0].cmd = TicCmd::default();
        assert_eq!(g.sight_range(0) >> 16, still, "still at light {}", light);
        g.players[0].cmd.sidemove = -5;
        assert_eq!(g.sight_range(0) >> 16, moving, "moving at light {}", light);
    }
    g.players[0].cmd = TicCmd::default();
    set_light(&mut g, b, 160);
    assert_eq!(g.visibility(0), 10);
    g.players[0].extralight = 1; assert_eq!(g.visibility(0), 18);
    g.players[0].extralight = 0;
    g.mo_mut(b).flags |= MF_SHADOWED; assert_eq!(g.visibility(0), 4);
    set_light(&mut g, b, 40); assert_eq!(g.visibility(0), 0); // clamped at 0
    g.mo_mut(b).flags &= !MF_SHADOWED;
    // the meter shows 0 for a dead player
    set_light(&mut g, b, 255);
    assert_eq!(crate::ui::statusbar::meter_value(&g), 15);
    g.players[0].playerstate = PST_DEAD; g.players[0].health = 0;
    assert_eq!(crate::ui::statusbar::meter_value(&g), 0);
}

#[test]
fn meter_pixels() {
    let mut scr = vec![7u8; 320 * 200];
    crate::ui::statusbar::draw_meter(&mut scr, 12);
    for y in 191..=196 { for x in 106..=141 {
        let c = scr[y * 320 + x];
        let k = (x - 106) / 2 + 1;
        let seg = (x - 106) % 2 == 0 && (192..=195).contains(&y);
        let want = if !seg { 0 } else if k > 12 { 100 } else if k <= 4 { 112 } else if k <= 10 { 231 } else { 176 };
        assert_eq!(c, want, "pixel {},{}", x, y);
    } }
    assert_eq!(scr[190 * 320 + 106], 7); assert_eq!(scr[191 * 320 + 105], 7); assert_eq!(scr[191 * 320 + 142], 7);
}

#[test]
fn noticing_distance_light_and_cone() {
    let Some(mut g) = new_game() else { return };
    let b = body(&g);
    place(&mut g, b, PX, PY, 0);
    set_light(&mut g, b, 160); // still: range 768
    // monster east of the player, facing west (toward the player) at distance 200
    let m = spawn(&mut g, MT_ZOMBIEMAN, PX + 200, PY, 180);
    assert!(g.notices(m, b, true));
    // dark: range 0, but 64 units or less is always noticed, from any direction
    set_light(&mut g, b, 0);
    assert!(!g.notices(m, b, false));
    place(&mut g, m, PX + 60, PY, 0); // facing away
    assert!(g.notices(m, b, true));
    place(&mut g, m, PX + 70, PY, 180);
    assert!(!g.notices(m, b, false));
    // cone: light 160 -> range 768; distance 500
    set_light(&mut g, b, 160);
    place(&mut g, m, PX + 500, PY, 180); assert!(g.notices(m, b, true));          // ahead
    place(&mut g, m, PX + 500, PY, 180 + 50); assert!(!g.notices(m, b, true));    // 50 deg: range 384 < 500
    assert!(g.notices(m, b, false));                                              // all around: full range
    place(&mut g, m, PX + 300, PY, 180 + 50); assert!(g.notices(m, b, true));     // 300 < 384
    place(&mut g, m, PX + 300, PY, 180 + 90); assert!(!g.notices(m, b, true));    // 90 deg: range 0
    place(&mut g, m, PX + 300, PY, 180 + 89); assert!(g.notices(m, b, true));
    place(&mut g, m, PX + 300, PY, 180 - 89); assert!(g.notices(m, b, true));
    place(&mut g, m, PX + 300, PY, 0); assert!(!g.notices(m, b, true));           // facing away
    // moving raises the range: light 96 gives 384 still, 672 moving
    set_light(&mut g, b, 96);
    place(&mut g, m, PX + 500, PY, 180);
    g.players[0].cmd = TicCmd::default(); assert!(!g.notices(m, b, true));
    g.players[0].cmd.forwardmove = 25; assert!(g.notices(m, b, true));
    // a dead player isn't noticed
    g.players[0].health = 0; assert!(!g.notices(m, b, false));
}

#[test]
fn hearing_reach_by_weapon() {
    let Some(mut g) = new_game() else { return };
    let b = body(&g);
    place(&mut g, b, PX, PY, 0);
    let near = spawn(&mut g, MT_ZOMBIEMAN, PX + 100, PY, 0);
    let mid = spawn(&mut g, MT_ZOMBIEMAN, PX + 200, PY + 100, 0);
    let s_near = sector_of(&g, near); let s_b = sector_of(&g, b);
    assert_eq!(s_near, s_b);
    let d_near = approx_distance(g.mo(near).x - g.mo(b).x, g.mo(near).y - g.mo(b).y) >> 16;
    let d_mid = approx_distance(g.mo(mid).x - g.mo(b).x, g.mo(mid).y - g.mo(b).y) >> 16;
    for (w, reach) in [(WP_FIST, 0), (WP_CHAINSAW, 384), (WP_PISTOL, 640), (WP_PLASMA, 768), (WP_SHOTGUN, 1024), (WP_SUPERSHOTGUN, 1024),
                       (WP_CHAINGUN, 1024), (WP_MISSILE, 1024), (WP_BFG, 1536)] {
        // scale the scene so the reach boundary lies between the two monsters
        g.players[0].readyweapon = w;
        for &m in &[near, mid] { g.mo_mut(m).target = None; }
        g.noise_alert(b);
        assert_eq!(g.mo(near).target.is_some(), d_near < reach, "weapon {}", w);
        assert_eq!(g.mo(mid).target.is_some(), d_mid < reach, "weapon {}", w);
    }
    // chainsaw: exactly at the boundary (distance must be < reach)
    g.players[0].readyweapon = WP_CHAINSAW;
    place(&mut g, near, PX + 384, PY, 0); g.mo_mut(near).target = None;
    if sector_of(&g, near) == s_b { g.noise_alert(b); assert!(g.mo(near).target.is_none()); }
    place(&mut g, near, PX + 383, PY, 0);
    if sector_of(&g, near) == s_b { g.noise_alert(b); assert!(g.mo(near).target.is_some()); assert_eq!(g.mo(near).lastseen, g.lvl().leveltime); }
    // awake objects (not in "look for a target") don't hear, dead ones neither
    g.mo_mut(near).target = None;
    let see = g.info.mobjinfo[MT_ZOMBIEMAN].seestate; g.mo_mut(near).state = see;
    g.noise_alert(b); assert!(g.mo(near).target.is_none());
}

#[test]
fn hearing_through_sectors_doors_and_sound_blocks() {
    let Some(mut g) = new_game() else { return };
    let b = body(&g);
    place(&mut g, b, PX, PY, 0);
    g.players[0].readyweapon = WP_SHOTGUN;
    let sb = sector_of(&g, b);
    // find a two-sided line of the player's sector with an open neighbor
    let lines: Vec<usize> = (0..g.map().lines.len()).filter(|&i| {
        let l = &g.map().lines[i];
        l.backsector.is_some() && (l.frontsector == sb || l.backsector == Some(sb)) }).collect();
    let mut tested = false;
    for li in lines {
        let l = g.map().lines[li].clone();
        let other = if l.frontsector == sb { l.backsector.unwrap() } else { l.frontsector };
        let (o_f, o_c) = (g.map().sectors[other].floorheight, g.map().sectors[other].ceilingheight);
        let (s_f, s_c) = (g.map().sectors[sb].floorheight, g.map().sectors[sb].ceilingheight);
        if o_c.min(s_c) - o_f.max(s_f) <= 0 { continue; }
        // a point inside the other sector: the sector's sound origin
        let (ox, oy) = g.map().sectors[other].soundorg;
        if g.map().sector_at(ox, oy) != other { continue; }
        let m = spawn(&mut g, MT_IMP, ox >> 16, oy >> 16, 0);
        if sector_of(&g, m) != other { continue; }
        let d = approx_distance(g.mo(m).x - g.mo(b).x, g.mo(m).y - g.mo(b).y) >> 16;
        if d >= 1024 { continue; }
        // open: heard
        g.noise_alert(b); assert!(g.mo(m).target.is_some(), "open neighbor hears");
        // sound-blocking line: noise value 2 in the neighbor, half reach
        g.mo_mut(m).target = None;
        let between: Vec<usize> = (0..g.map().lines.len()).filter(|&i| { let l = &g.map().lines[i];
            l.backsector.is_some() && (l.frontsector == sb || l.backsector == Some(sb)) }).collect();
        for &i in &between { g.map_mut().lines[i].flags |= crate::game::level::ML_SOUNDBLOCK; }
        g.noise_alert(b);
        assert_eq!(g.map().sectors[other].soundtraversed, 2);
        assert_eq!(g.mo(m).target.is_some(), d < 512, "half reach at distance {}", d);
        for &i in &between { g.map_mut().lines[i].flags &= !crate::game::level::ML_SOUNDBLOCK; }
        // closed door: the neighbor's ceiling down to its floor
        g.mo_mut(m).target = None;
        let save_c = g.map().sectors[other].ceilingheight;
        g.map_mut().sectors[other].ceilingheight = o_f;
        g.noise_alert(b);
        let reached = g.map().sectors[other].validcount == g.g.validcount;
        if !reached { assert!(g.mo(m).target.is_none(), "closed door stops the noise"); }
        g.map_mut().sectors[other].ceilingheight = save_c;
        tested = true;
        break;
    }
    assert!(tested, "no suitable neighbor sector found");
}

/// Run tics with the player standing still.
fn run(g: &mut Game, n: i32) { for _ in 0..n { let c = [TicCmd::default(); 4]; g.ticker(&c); g.gametic += 1; } }

#[test]
fn waking_ambush_and_giving_up() {
    let Some(mut g) = new_game() else { return };
    let b = body(&g);
    place(&mut g, b, PX, PY, 0);
    g.players[0].cheats |= CF_GODMODE;
    set_light(&mut g, b, 0); // dark: v = 0, only touching is noticed
    // ordinary monster that heard a shot wakes at its next look, even in the dark
    let z = spawn(&mut g, MT_ZOMBIEMAN, PX + 200, PY, 180);
    let a = spawn(&mut g, MT_ZOMBIEMAN, PX + 200, PY + 60, 180);
    g.mo_mut(a).flags |= MF_AMBUSH;
    g.players[0].readyweapon = WP_PISTOL;
    g.noise_alert(b);
    assert!(g.mo(z).target == Some(b) && g.mo(a).target == Some(b));
    run(&mut g, 12);
    let see = g.info.mobjinfo[MT_ZOMBIEMAN].seestate;
    let spawn_st = g.info.mobjinfo[MT_ZOMBIEMAN].spawnstate;
    assert_ne!(g.info.states[g.mo(z).state as usize].action, Action::LookForATarget, "ordinary monster woke");
    assert_eq!(g.info.states[g.mo(a).state as usize].action, Action::LookForATarget, "ambush monster stays asleep in the dark");
    assert_eq!(g.mo(a).target, Some(b), "and keeps its target");
    let _ = see;
    // the awake monster can't notice the player in the dark: after 175 tics it gives up
    let woke_at = g.mo(z).lastseen;
    let mut gave_up_at = None;
    for _ in 0..400 {
        run(&mut g, 1);
        if g.mo(z).target.is_none() { gave_up_at = Some(g.lvl().leveltime); break; }
    }
    let t = gave_up_at.expect("monster gave up");
    assert!(t - 1 - woke_at >= 175 && t - 1 - woke_at <= 180, "gave up {} tics after last seen", t - 1 - woke_at);
    let st = g.mo(z).state;
    assert!(st == spawn_st || g.info.states[st as usize].action == Action::LookForATarget, "back in its spawn state");
    // light the room: the ambush monster (facing the player) notices and wakes
    set_light(&mut g, b, 255);
    run(&mut g, 12);
    assert_ne!(g.info.states[g.mo(a).state as usize].action, Action::LookForATarget, "ambush monster woke in the light");
}

#[test]
fn chase_keeps_lastseen_while_noticed() {
    let Some(mut g) = new_game() else { return };
    let b = body(&g);
    place(&mut g, b, PX, PY, 0);
    g.players[0].cheats |= CF_GODMODE;
    set_light(&mut g, b, 255);
    let z = spawn(&mut g, MT_ZOMBIEMAN, PX + 300, PY, 180);
    run(&mut g, 300);
    assert_eq!(g.mo(z).target, Some(b));
    assert!(g.lvl().leveltime - g.mo(z).lastseen < 20, "lastseen follows the clock while the player is noticed");
}

#[test]
fn backstab_triples_damage() {
    let Some(mut g) = new_game() else { return };
    let b = body(&g);
    place(&mut g, b, PX, PY, 0);
    // victim facing away from the player (east, player to the west): behind
    let m = spawn(&mut g, MT_BARON, PX + 100, PY, 0);
    let h0 = g.mo(m).health;
    g.damage_mobj(m, Some(b), Some(b), 10);
    assert_eq!(h0 - g.mo(m).health, 30, "unaware and from behind: x3");
    // now it has a target: no longer unaware
    let h1 = g.mo(m).health;
    g.damage_mobj(m, Some(b), Some(b), 10);
    assert_eq!(h1 - g.mo(m).health, 10);
    // facing the player: not behind
    let m2 = spawn(&mut g, MT_BARON, PX + 100, PY + 40, 180);
    let h = g.mo(m2).health; g.damage_mobj(m2, Some(b), Some(b), 10); assert_eq!(h - g.mo(m2).health, 10);
    // exactly 90 degrees is not behind
    let m3 = spawn(&mut g, MT_BARON, PX + 100, PY - 40, 270);
    let ang = point_to_angle2(g.mo(m3).x, g.mo(m3).y, g.mo(b).x, g.mo(b).y).wrapping_sub(g.mo(m3).angle);
    let h = g.mo(m3).health; g.damage_mobj(m3, Some(b), Some(b), 10);
    let want = if ang > ANG90 && ang < ANG270 { 30 } else { 10 };
    assert_eq!(h - g.mo(m3).health, want);
    // attacker not a player: no tripling
    let m4 = spawn(&mut g, MT_BARON, PX + 100, PY + 80, 0);
    let imp = spawn(&mut g, MT_IMP, PX, PY + 80, 0);
    let h = g.mo(m4).health; g.damage_mobj(m4, Some(imp), Some(imp), 10); assert_eq!(h - g.mo(m4).health, 10);
}

#[test]
fn save_keeps_lastseen() {
    let Some(mut g) = new_game() else { return };
    let b = body(&g);
    place(&mut g, b, PX, PY, 0);
    let z = spawn(&mut g, MT_ZOMBIEMAN, PX + 300, PY, 180);
    run(&mut g, 5);
    g.mo_mut(z).lastseen = 123456;
    g.savedescription = "test".into();
    let data = g.archive();
    // the object's record: find lastseen at offset 120 of the 154-byte block
    let needle = 123456i32.to_le_bytes();
    assert!(data.windows(4).any(|w| w == needle));
    let path = std::env::temp_dir().join("umbra_test.dsg");
    std::fs::write(&path, &data).unwrap();
    g.load_game(path.to_str().unwrap());
    g.do_load_game();
    let found = g.lvl().mobjs.iter().any(|m| !m.removed && m.typ == MT_ZOMBIEMAN && m.lastseen == 123456 && m.target.is_none());
    assert!(found, "lastseen restored, target none");
    // saving again gives the same bytes (except nothing changes)
    let again = g.archive();
    assert_eq!(data, again);
}

#[test]
fn freedoom_dehacked() {
    for (iwad, noclip) in [(IWAD.replace("freedoom2", "freedoom1"), Some("idclip")), (IWAD.to_string(), None)] {
        if !std::path::Path::new(&iwad).exists() { return; }
        let mut w = crate::wad::Wad::new();
        w.add_file(&iwad).unwrap();
        let mut info = crate::game::Info::new();
        let d = w.data(w.check("DEHACKED").unwrap()).to_vec();
        crate::game::dehacked::apply(&mut info, &d, true);
        assert_eq!(info.states[47].tics, 4);
        assert_eq!(info.states[48].tics, 3);
        for s in [185, 419, 685, 687, 689] { assert_eq!(info.states[s].frame, 32773); }
        if let Some(c) = noclip { assert_eq!(info.cheats["No Clipping 1"], c.as_bytes().to_vec()); }
        assert_ne!(info.text("cheat god mode on"), "");
    }
}
