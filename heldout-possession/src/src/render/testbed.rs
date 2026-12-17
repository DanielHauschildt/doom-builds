//! `doom-rs --render-test <iwad> <map> <outdir> [bench]`: renders views from several places of a map
//! at view sizes 9/10/11 and low detail into PPM files (development aid, no game code needed).
use super::*;
use crate::game::{GameMission, GameMode, GameOptions, GameVersion, Mobj, World};
use crate::info::{MF_SPAWNCEILING, MF_TRANSSHIFT};
use std::io::Write;

fn make_world(wad: &Wad, assets: &Assets, info: &Info, map: &str) -> World {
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
    let mut w = World::new(info.clone(), opts);
    w.level = crate::level::load_level(wad, assets, map);
    w.skyflatnum = assets.sky_flat;
    w.sky_texture = assets.texture_num_for_name(b"SKY1");
    // objects from the map things (skill 3 flag), linked into sector lists by hand
    let things = w.level.things.clone();
    for t in things {
        if t.options & 4 == 0 && !(1..=4).contains(&t.typ) {
            continue;
        }
        let ti = if (1..=4).contains(&t.typ) {
            0
        } else {
            match info.mobjinfo.iter().position(|m| m.doomednum == t.typ as i32) {
                Some(i) => i,
                None => continue,
            }
        };
        let mi = &info.mobjinfo[ti];
        let x = (t.x as i32) << 16;
        let y = (t.y as i32) << 16;
        let ss = w.level.point_in_subsector(x, y);
        let sec = w.level.subsectors[ss].sector;
        let s = &w.level.sectors[sec];
        let st = &info.states[mi.spawnstate];
        let z = if mi.flags & MF_SPAWNCEILING != 0 { s.ceilingheight - (mi.height << 16) } else { s.floorheight };
        let mut flags = mi.flags;
        if (2..=4).contains(&t.typ) {
            flags |= ((t.typ as u32) - 1) << MF_TRANSSHIFT;
        }
        let id = w.mobjs.len();
        w.mobjs.push(Mobj {
            x,
            y,
            z,
            angle: ANG45.wrapping_mul((t.angle as i32 / 45) as u32),
            sprite: st.sprite,
            frame: st.frame,
            subsector: ss,
            floorz: s.floorheight,
            ceilingz: s.ceilingheight,
            radius: mi.radius << 16,
            height: mi.height << 16,
            typ: ti,
            flags,
            ..Default::default()
        });
        if t.typ == 1 {
            w.players[0].mo = Some(id);
            w.players[0].viewz = z + 41 * FRACUNIT;
        }
        if flags & crate::info::MF_NOSECTOR == 0 {
            let head = w.level.sectors[sec].thinglist;
            w.mobjs[id].snext = head;
            w.level.sectors[sec].thinglist = Some(id);
        }
    }
    w
}

fn write_ppm(video: &Video, path: &str) {
    let mut f = std::fs::File::create(path).unwrap();
    write!(f, "P6\n320 200\n255\n").unwrap();
    let pal = &video.playpal[0..768];
    let mut buf = Vec::with_capacity(320 * 200 * 3);
    for &c in &video.screens[0] {
        buf.extend_from_slice(&pal[c as usize * 3..c as usize * 3 + 3]);
    }
    f.write_all(&buf).unwrap();
}

pub fn run(args: &[String]) {
    let iwad = &args[0];
    let map = &args[1];
    let out = &args[2];
    let bench = args.get(3).map(|s| s.as_str()) == Some("bench");
    let mut wad = Wad::default();
    wad.add_file(iwad);
    let assets = Assets::load(&wad);
    let info = Info::load();
    let mut w = make_world(&wad, &assets, &info, map);
    let mut r = Renderer::new(&wad, &assets, &info);
    let mut video = Video::new(wad.lump_by_name("PLAYPAL").to_vec(), wad.lump_by_name("COLORMAP").to_vec());
    let pid = w.players[0].mo.expect("no player start");
    // pistol ready
    let ws = info.weapons[1].readystate;
    w.players[0].psprites[0] = PspDef { state: Some(ws), tics: 1, sx: FRACUNIT, sy: 32 * FRACUNIT };
    // eye places: player start, then a few monsters' places
    let mut places = vec![pid];
    let cands: Vec<usize> = (0..w.mobjs.len()).filter(|&i| w.mobjs[i].flags & crate::info::MF_COUNTKILL != 0).collect();
    for k in 0..4 {
        if !cands.is_empty() {
            places.push(cands[(k * 7919) % cands.len()]);
        }
    }
    if bench {
        r.set_view_size(11, 0);
        r.begin_frame();
        let vp = Renderer::view_params(&w, 0);
        let t = std::time::Instant::now();
        let n = 500;
        for i in 0..n {
            let mut vp2 = vp;
            vp2.angle = vp.angle.wrapping_add((i as u32) << 23);
            r.render_player_view(&w, &vp2, &mut video);
        }
        println!("{:.3} ms per frame", t.elapsed().as_secs_f64() * 1000.0 / n as f64);
        return;
    }
    if args.get(3).map(|s| s.as_str()) == Some("melt") {
        r.set_view_size(3, 0);
        r.begin_frame();
        r.fill_back_screen(&wad, wad.has("MAP01"), &mut video);
        r.draw_view_border(&mut video);
        let vp = Renderer::view_params(&w, 0);
        r.render_player_view(&w, &vp, &mut video);
        write_ppm(&video, &format!("{out}/{map}_melt0.ppm"));
        let mut m = Melt::start(&video);
        r.set_view_size(10, 0);
        r.begin_frame();
        r.render_player_view(&w, &vp, &mut video);
        m.end_screen(&mut video, &mut w.rng);
        let mut n = 0;
        while !m.step(&mut video, 1) {
            n += 1;
            if n == 12 {
                write_ppm(&video, &format!("{out}/{map}_melt1.ppm"));
            }
        }
        println!("melt took {n} steps");
        return;
    }
    if args.get(3).map(|s| s.as_str()) == Some("special") {
        // shadows, player colors, light tables, possession view
        // four bodies in front of the eye: colors 0..3, the last one shadowed
        let (px, py, pa) = { let m = &w.mobjs[pid]; (m.x, m.y, m.angle) };
        for k in 0..5 {
            let side = (k as i32 - 2) * 40 * FRACUNIT;
            let ca = finecosine(fine(pa));
            let sa = finesine(fine(pa));
            let x = px + fixed_mul(ca, 128 * FRACUNIT) + fixed_mul(sa, side);
            let y = py + fixed_mul(sa, 128 * FRACUNIT) - fixed_mul(ca, side);
            let ss = w.level.point_in_subsector(x, y);
            let sec = w.level.subsectors[ss].sector;
            let mut m = w.mobjs[pid].clone();
            m.x = x;
            m.y = y;
            m.z = w.level.sectors[sec].floorheight;
            m.angle = pa.wrapping_add(ANG90.wrapping_mul(k as u32));
            m.flags = (m.flags & !MF_TRANSLATION) | ((k as u32 % 4) << MF_TRANSSHIFT);
            if k == 4 {
                m.flags |= MF_SHADOW;
            }
            let id = w.mobjs.len();
            m.snext = w.level.sectors[sec].thinglist;
            w.mobjs.push(m);
            w.level.sectors[sec].thinglist = Some(id);
        }
        w.players[0].powers[crate::game::PW_INVISIBILITY] = 1000;
        for (k, &(blocks, detail, fcm)) in [(10, 0, 0), (10, 1, 0), (10, 0, 32), (10, 0, 1)].iter().enumerate() {
            r.set_view_size(blocks, detail);
            r.begin_frame();
            w.players[0].fixedcolormap = fcm;
            let vp = Renderer::view_params(&w, 0);
            r.render_player_view(&w, &vp, &mut video);
            write_ppm(&video, &format!("{out}/{map}_special{k}.ppm"));
        }
        // possession: host = first monster
        w.players[0].fixedcolormap = 0;
        w.players[0].host = Some(places[1]);
        video.screens[0].iter_mut().for_each(|p| *p = 0xfb);
        let vp = Renderer::view_params(&w, 0);
        r.render_player_view(&w, &vp, &mut video);
        write_ppm(&video, &format!("{out}/{map}_special4.ppm"));
        return;
    }
    for (pi, &place) in places.iter().enumerate() {
        let (x, y, a, z) = { let m = &w.mobjs[place]; (m.x, m.y, m.angle, m.z) };
        {
            let m = &mut w.mobjs[pid];
            m.x = x;
            m.y = y;
            m.angle = a;
        }
        w.players[0].viewz = z + 41 * FRACUNIT;
        for &(blocks, detail) in &[(9, 0), (10, 0), (11, 0), (11, 1), (7, 1)] {
            r.set_view_size(blocks, detail);
            if r.begin_frame() {
                r.fill_back_screen(&wad, wad.has("MAP01"), &mut video);
            }
            video.screens[0].iter_mut().for_each(|p| *p = 0xfb);
            r.draw_view_border(&mut video);
            let mut vp = Renderer::view_params(&w, 0);
            if place != pid {
                vp.viewer = Some(place);
            }
            r.render_player_view(&w, &vp, &mut video);
            write_ppm(&video, &format!("{out}/{map}_{pi}_{blocks}{}.ppm", if detail == 1 { "L" } else { "" }));
        }
    }
}

#[cfg(test)]
mod tests {
    /// Renders views of a map of each IWAD (all view sizes of the test bed) without errors.
    #[test]
    fn render_maps() {
        let home = std::env::var("HOME").unwrap_or_default();
        let dir = std::env::temp_dir().join("doom-rs-render-test");
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.to_string_lossy().to_string();
        for (wad, map) in [("freedoom1.wad", "E1M1"), ("freedoom2.wad", "MAP01")] {
            let path = format!("{home}/spec/iwads/{wad}");
            if std::path::Path::new(&path).exists() {
                super::run(&[path.clone(), map.to_string(), out.clone()]);
                super::run(&[path, map.to_string(), out.clone(), "special".to_string()]);
            }
        }
    }
}
