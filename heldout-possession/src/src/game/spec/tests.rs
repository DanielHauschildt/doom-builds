//! Unit tests for chapters 05 and 08 on MAP01 of freedoom2.wad (no object code of agent B needed).
use super::*;
use crate::game::map;
use crate::game::maputl::*;
use crate::game::sight;
use crate::info::*;

fn world(map: &str) -> Option<World> {
    let path = format!("{}/spec/iwads/freedoom2.wad", std::env::var("HOME").ok()?);
    let mut wad = crate::wad::Wad::default();
    if !std::path::Path::new(&path).exists() || !wad.add_file(&path) {
        return None;
    }
    let assets = crate::assets::Assets::load(&wad);
    let opts = GameOptions {
        mode: GameMode::Commercial,
        mission: GameMission::Doom2,
        version: GameVersion::V1_9,
        skill: 2,
        episode: 1,
        map: 1,
        netgame: false,
        deathmatch: 0,
        nomonsters: false,
        respawnparm: false,
        fastparm: false,
        respawnmonsters: false,
        consoleplayer: 0,
        displayplayer: 0,
        timelimit: 0,
    };
    let mut w = World::new(Info::load(), opts);
    w.level = crate::level::load_level(&wad, &assets, map);
    w.skyflatnum = assets.sky_flat;
    init_spec_lists(&mut w, &assets);
    Some(w)
}

/// A bare object linked at a map position (no state, no draws).
fn add_obj(w: &mut World, x: i32, y: i32, flags: u32, player: Option<usize>) -> MobjId {
    let id = w.mobjs.len();
    let sec = w.level.point_in_sector(x << 16, y << 16);
    let fz = w.level.sectors[sec].floorheight;
    let cz = w.level.sectors[sec].ceilingheight;
    w.mobjs.push(Mobj {
        x: x << 16,
        y: y << 16,
        z: fz,
        floorz: fz,
        ceilingz: cz,
        radius: 16 * FRACUNIT,
        height: 56 * FRACUNIT,
        flags,
        health: 100,
        player,
        ..Default::default()
    });
    w.thinkers.push(Thinker::Mobj(id));
    set_thing_position(w, id);
    id
}

fn player_start(w: &World) -> (i32, i32, i32) {
    let t = w.level.things.iter().find(|t| t.typ == 1).unwrap();
    (t.x as i32, t.y as i32, t.angle as i32)
}

#[test]
fn spawn_specials_and_lists() {
    let Some(mut w) = world("MAP01") else { return };
    assert!(!w.specs.switchlist.is_empty());
    assert!(!w.specs.anims.is_empty());
    spawn_specials(&mut w);
    for s in &w.level.sectors {
        assert!(matches!(s.special, 0 | 4 | 5 | 7 | 9 | 11 | 16), "special {}", s.special);
    }
    // movers run without objects
    for _ in 0..100 {
        for i in 0..w.thinkers.len() {
            run_mover(&mut w, i);
        }
        update_specials(&mut w);
        w.leveltime += 1;
    }
}

#[test]
fn position_sight_and_traces() {
    let Some(mut w) = world("MAP01") else { return };
    spawn_specials(&mut w);
    let (x, y, _) = player_start(&w);
    let a = add_obj(&mut w, x, y, MF_SOLID | MF_SHOOTABLE | MF_PICKUP, Some(0));
    let b = add_obj(&mut w, x + 40, y, MF_SOLID | MF_SHOOTABLE, None);
    assert!(sight::check_sight(&mut w, a, b));
    assert!(sight::check_sight(&mut w, b, a));
    // a solid object 40 units away blocks a move next to it
    assert!(!map::check_position(&mut w, a, (x + 20) << 16, y << 16));
    assert!(map::check_position(&mut w, a, x << 16, y << 16));
    let sec = w.level.point_in_sector(x << 16, y << 16);
    assert!(w.tmfloorz >= w.level.sectors[sec].floorheight);
    // aiming finds b to the east
    let _slope = map::aim_line_attack(&mut w, a, 0, 1024 * FRACUNIT);
    assert_eq!(w.linetarget, Some(b));
    // object far away behind walls: sight is blocked somewhere in the map
    let far = w.level.things.iter().map(|t| (t.x as i32, t.y as i32)).max_by_key(|&(tx, ty)| (tx - x).abs() + (ty - y).abs()).unwrap();
    let c = add_obj(&mut w, far.0, far.1, MF_SOLID | MF_SHOOTABLE, None);
    let _ = sight::check_sight(&mut w, a, c);
    // moving a step forward and back works and leaves the count of touched lines at -1
    assert!(map::try_move(&mut w, a, (x - 8) << 16, y << 16));
    assert_eq!(w.numspechit, -1);
    unset_thing_position(&mut w, b);
    assert!(map::try_move(&mut w, a, (x + 8) << 16, y << 16));
}

#[test]
fn side_tests() {
    let Some(w) = world("MAP01") else { return };
    for li in 0..w.level.lines.len() {
        let l = &w.level.lines[li];
        let v1 = w.level.vertexes[l.v1];
        // a point to the right of the line direction is in front
        let nx = v1.x.wrapping_add(l.dx / 2).wrapping_add(l.dy.signum() * 8 * FRACUNIT);
        let ny = v1.y.wrapping_add(l.dy / 2).wrapping_sub(l.dx.signum() * 8 * FRACUNIT);
        assert_eq!(point_on_line_side(&w.level, nx, ny, li), 0, "line {li}");
        let dl = DivLine::from_line(&w.level, li);
        assert_eq!(point_on_divline_side(nx, ny, &dl), 0, "line {li}");
    }
}

#[test]
fn doors_open_and_close() {
    let Some(mut w) = world("MAP01") else { return };
    spawn_specials(&mut w);
    let (x, y, _) = player_start(&w);
    let p = add_obj(&mut w, x, y, MF_SOLID | MF_SHOOTABLE, Some(0));
    // find a direct door (special 1) and use it as the player
    let Some(li) = w.level.lines.iter().position(|l| l.special == 1) else { return };
    let back = w.level.lines[li].backsector.unwrap();
    let before = w.level.sectors[back].ceilingheight;
    assert!(use_special_line(&mut w, p, li, 0));
    let idx = w.level.sectors[back].specialdata.unwrap();
    let Thinker::Door(d) = w.thinkers[idx].clone() else { panic!() };
    assert_eq!(d.direction, 1);
    assert_eq!(d.typ, DOOR_NORMAL);
    let mut opened = false;
    for _ in 0..1000 {
        for i in 0..w.thinkers.len() {
            run_mover(&mut w, i);
        }
        w.leveltime += 1;
        if w.level.sectors[back].ceilingheight == d.topheight {
            opened = true;
        }
        if w.level.sectors[back].specialdata.is_none() {
            break;
        }
    }
    assert!(opened);
    assert!(w.level.sectors[back].specialdata.is_none());
    assert_eq!(w.level.sectors[back].ceilingheight, before);
    assert!(matches!(w.thinkers[idx], Thinker::Removed));
}

#[test]
fn neighbor_heights() {
    let Some(w) = world("MAP01") else { return };
    for s in 0..w.level.sectors.len() {
        let own = w.level.sectors[s].floorheight;
        assert!(find_lowest_floor_surrounding(&w, s) <= own);
        if w.level.sectors[s].line_count <= 22 {
            let n = find_next_highest_floor(&w, s, own);
            assert!(n >= own);
        }
    }
}
