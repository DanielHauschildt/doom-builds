//! Hidden test hook: `doom-rs -rendertest <iwad> <map> <out.png> [x y angle_deg] [key=value ...]`
//! keys: size=3..11 detail=0|1 extra=0..2 fixed=0|1|32 psprite=<state> flash=<state> shadow=1 color=1 z=<eye z units>
//!       bench=<frames> invis=<tics> melt=<steps> sky=<texture name> look=<deg extra turn>
use super::{RenderInput, Renderer, Melt};
use crate::fixed::*;
use crate::game::level::Map;
use crate::game::types::{Mobj, Player};
use crate::tables::{MOBJINFO, STATES, MF_NOT_IN_SECTOR_LIST, MF_HANGS_FROM_CEILING, MF_SHADOWED, MF_COUNTS_AS_KILL};

pub fn write_png(path: &str, screen: &[u8], playpal: &[u8]) {
    let mut ppm = format!("P6\n320 200\n255\n").into_bytes();
    for &c in &screen[..320 * 200] {
        for k in 0..3 {
            let v = playpal[c as usize * 3 + k];
            ppm.push(crate::tables::GAMMA[0][v as usize] & !3);
        }
    }
    let tmp = format!("{}.ppm", path);
    std::fs::write(&tmp, &ppm).expect("write ppm");
    let ok = std::process::Command::new("convert").arg(&tmp).arg("-scale").arg("200%").arg(path).status().map(|s| s.success()).unwrap_or(false);
    if ok { let _ = std::fs::remove_file(&tmp); } else { eprintln!("convert failed; left {}", tmp); }
}

fn spawn_things(map: &mut Map, mobjs: &mut Vec<Mobj>, shadow: bool, color: bool) -> Option<u32> {
    let mut player = None;
    let things = map.things.clone();
    for t in &things {
        let typ = if t.typ == 1 { Some(0usize) } else if (2..=4).contains(&t.typ) || t.typ == 11 { None }
            else if t.options & 16 != 0 || t.options & 4 == 0 { None }
            else { MOBJINFO.iter().position(|m| m.doomednum == t.typ as i32) };
        let Some(typ) = typ else { continue };
        let info = &MOBJINFO[typ];
        let x = (t.x as i32) << 16;
        let y = (t.y as i32) << 16;
        let ss = map.point_in_subsector(x, y);
        let sec = map.subsectors[ss].sector;
        let st = &STATES[info.spawnstate as usize];
        let mut flags = info.flags;
        if shadow && flags & MF_COUNTS_AS_KILL != 0 { flags |= MF_SHADOWED; }
        if color && flags & MF_COUNTS_AS_KILL != 0 { flags |= 1 << 26; }
        let z = if flags & MF_HANGS_FROM_CEILING != 0 { map.sectors[sec].ceilingheight - info.height } else { map.sectors[sec].floorheight };
        let id = mobjs.len() as u32;
        let mut mo = Mobj {
            x, y, z, angle: ANG45.wrapping_mul((t.angle as i32 / 45) as u32), sprite: st.sprite, frame: st.frame, subsector: ss,
            flags, typ, state: info.spawnstate, health: info.spawnhealth, radius: info.radius, height: info.height,
            floorz: map.sectors[sec].floorheight, ceilingz: map.sectors[sec].ceilingheight, ..Default::default()
        };
        if typ == 0 { player = Some(id); }
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            mo.snext = map.sectors[sec].thinglist;
            if let Some(h) = mo.snext { mobjs[h as usize].sprev = Some(id); }
            map.sectors[sec].thinglist = Some(id);
        }
        mobjs.push(mo);
    }
    player
}

pub fn render_test_main(args: &[String]) {
    if args.len() < 3 { crate::fatal("usage: -rendertest <iwad> <map> <out.png> [x y angle] [key=value...]"); }
    let mut wad = crate::wad::Wad::new();
    wad.add_file(&args[0]).unwrap_or_else(|e| crate::fatal(&e));
    let assets = crate::assets::Assets::load(&wad);
    let res = crate::assets::Resolver { assets: &assets, wad: &wad };
    let mut map = Map::load(&wad, &args[1].to_ascii_uppercase(), &res);
    let out = &args[2];
    let mut pos: Vec<f64> = Vec::new();
    let mut kv = std::collections::HashMap::new();
    for a in &args[3..] {
        if let Some((k, v)) = a.split_once('=') { kv.insert(k.to_string(), v.to_string()); }
        else if let Ok(n) = a.parse::<f64>() { pos.push(n); }
    }
    let t0 = std::time::Instant::now();
    let mut r = Renderer::new(&wad, &assets);
    eprintln!("renderer init {:?}", t0.elapsed());
    let mut mobjs = Vec::new();
    let pl = spawn_things(&mut map, &mut mobjs, kv.get("shadow").is_some(), kv.get("color").is_some());
    let pid = match pl {
        Some(p) => p,
        None => { mobjs.push(Mobj::default()); (mobjs.len() - 1) as u32 }
    };
    if pos.len() >= 2 {
        let p = &mut mobjs[pid as usize];
        p.x = (pos[0] * 65536.0) as i32;
        p.y = (pos[1] * 65536.0) as i32;
        p.subsector = map.point_in_subsector(p.x, p.y);
        if pos.len() >= 3 { p.angle = ((pos[2] / 360.0) * 4294967296.0) as i64 as u32; }
    }
    if let Some(k) = kv.get("atsky").and_then(|v| v.parse::<usize>().ok()) {
        let sky: Vec<usize> = (0..map.things.len()).filter(|&i| {
            let t = map.things[i];
            map.sectors[map.sector_at((t.x as i32) << 16, (t.y as i32) << 16)].ceilingpic == assets.skyflatnum
        }).collect();
        if !sky.is_empty() { kv.insert("at".into(), sky[k % sky.len()].to_string()); }
    }
    if let Some(k) = kv.get("atdark").and_then(|v| v.parse::<usize>().ok()) {
        let dark: Vec<usize> = (0..map.things.len()).filter(|&i| {
            let t = map.things[i];
            let sec = &map.sectors[map.sector_at((t.x as i32) << 16, (t.y as i32) << 16)];
            sec.lightlevel <= 112 && sec.ceilingheight - sec.floorheight > 48 * FRACUNIT
        }).collect();
        if !dark.is_empty() { kv.insert("at".into(), dark[k % dark.len()].to_string()); }
    }
    let kv = kv;
    let geti = |k: &str, d: i32| -> i32 { kv.get(k).and_then(|v| v.parse().ok()).unwrap_or(d) };
    if let Some(n) = kv.get("at").and_then(|v| v.parse::<usize>().ok()) {
        let t = map.things[n % map.things.len()];
        let p = &mut mobjs[pid as usize];
        p.x = (t.x as i32) << 16; p.y = (t.y as i32) << 16;
        p.angle = ANG45.wrapping_mul((t.angle as i32 / 45) as u32);
    }
    {
        let p = &mut mobjs[pid as usize];
        if let Some(a) = kv.get("ang").and_then(|v| v.parse::<f64>().ok()) { p.angle = ((a / 360.0) * 4294967296.0) as i64 as u32; }
        p.angle = p.angle.wrapping_add(((geti("look", 0) as f64 / 360.0) * 4294967296.0) as i64 as u32);
        let sec = map.sector_at(p.x, p.y);
        p.z = map.sectors[sec].floorheight;
        p.subsector = map.point_in_subsector(p.x, p.y);
    }
    let mut player = Player::default();
    player.mo = Some(pid);
    let pz = mobjs[pid as usize].z;
    player.viewz = match kv.get("z") { Some(z) => (z.parse::<f64>().unwrap() * 65536.0) as i32, None => pz + 41 * FRACUNIT };
    player.extralight = geti("extra", 0);
    player.fixedcolormap = geti("fixed", 0);
    player.powers[crate::game::types::PW_INVISIBILITY] = geti("invis", 0);
    let ps = geti("psprite", -1);
    if ps >= 0 { player.psprites[0].state = Some(ps); player.psprites[0].sx = 1; player.psprites[0].sy = 32 * FRACUNIT; }
    let fl = geti("flash", -1);
    if fl >= 0 { player.psprites[1].state = Some(fl); player.psprites[1].sx = 1; player.psprites[1].sy = 32 * FRACUNIT; }
    let doom2 = wad.check("MAP01").is_some();
    let skyname = kv.get("sky").cloned().unwrap_or_else(|| if doom2 { "SKY1".into() } else { "SKY1".into() });
    let skytexture = assets.check_texture(skyname.as_bytes()).unwrap_or(0);
    r.set_view_size(geti("size", 10), geti("detail", 0));
    r.apply_view_size();
    let mut screen = vec![0u8; 320 * 200];
    let mut back = vec![0u8; 320 * 200];
    r.fill_back_screen(doom2, &mut back);
    r.draw_view_border(&back, &mut screen);
    let input = RenderInput {
        map: &map, mobjs: &mobjs, player: &player, states: &STATES, texturetranslation: &[], flattranslation: &[],
        skytexture, leveltime: 1,
    };
    if geti("sweep", 0) != 0 {
        let mut mobjs2 = mobjs.clone();
        let mut worst = 0.0f64;
        let mut total = 0.0f64;
        let mut n = 0;
        let mut homs = 0;
        for ti in 0..map.things.len() {
            let t = map.things[ti];
            for a in 0..8u32 {
                let x = (t.x as i32) << 16; let y = (t.y as i32) << 16;
                let sec = map.sector_at(x, y);
                {
                    let p = &mut mobjs2[pid as usize];
                    p.x = x; p.y = y; p.angle = a.wrapping_mul(ANG45).wrapping_add(0x1234567);
                    p.subsector = map.point_in_subsector(x, y);
                }
                let mut pl2 = player.clone();
                pl2.viewz = map.sectors[sec].floorheight + 41 * FRACUNIT;
                if pl2.viewz >= map.sectors[sec].ceilingheight - 4 * FRACUNIT { continue; }
                let inp = RenderInput { map: &map, mobjs: &mobjs2, player: &pl2, states: &STATES, texturetranslation: &[], flattranslation: &[], skytexture, leveltime: 1 };
                let (vx, vy, vw, vh) = r.view_window();
                for yy in vy..vy + vh { for xx in vx..vx + vw { screen[yy * 320 + xx] = 251; } }
                if std::env::var("SWEEP_VERBOSE").is_ok() { eprintln!("thing {} angle {}", ti, a * 45); }
                let t0 = std::time::Instant::now();
                r.render_player_view(&inp, &mut screen);
                let el = t0.elapsed().as_secs_f64() * 1000.0;
                worst = worst.max(el); total += el; n += 1;
                let mut hom = 0;
                for yy in vy..vy + vh { for xx in vx..vx + vw { if screen[yy * 320 + xx] == 251 { hom += 1; } } }
                if hom > 0 { homs += 1; if homs <= 5 { eprintln!("HOM {} px at thing {} angle {}", hom, ti, a * 45); } }
            }
        }
        eprintln!("sweep: {} views, avg {:.3} ms, worst {:.3} ms, {} with HOM", n, total / n as f64, worst, homs);
        return;
    }
    let bench = geti("bench", 0);
    if bench > 0 {
        let t = std::time::Instant::now();
        for _ in 0..bench { r.render_player_view(&input, &mut screen); }
        let el = t.elapsed();
        eprintln!("{} frames: {:.3} ms/frame", bench, el.as_secs_f64() * 1000.0 / bench as f64);
    }
    if geti("hom", 0) != 0 {
        let (vx, vy, vw, vh) = r.view_window();
        for y in vy..vy + vh { for x in vx..vx + vw { screen[y * 320 + x] = 251; } }
        r.render_player_view(&input, &mut screen);
        let mut n = 0;
        for y in vy..vy + vh { for x in vx..vx + vw { if screen[y * 320 + x] == 251 { n += 1; if n < 4 { eprintln!("HOM at screen x {} y {}", x, y); } } } }
        eprintln!("HOM pixels (color 251 left): {}", n);
    }
    r.render_player_view(&input, &mut screen);
    let melt = geti("melt", 0);
    if melt > 0 {
        // melt from a picture of all color 176 (red) to the view
        let old = vec![176u8; 320 * 200];
        let new = screen.clone();
        let mut m = Melt::new();
        let mut rng = crate::random::Random::default();
        m.start(&old, &new, &mut rng);
        let mut s = old.clone();
        for _ in 0..melt { m.step(1, &mut s); }
        screen = s;
    }
    let mo = &mobjs[pid as usize];
    eprintln!("view at ({}, {}) angle {:.1} z {} sector {} light {}; seen lines {}", mo.x >> 16, mo.y >> 16,
        mo.angle as f64 * 360.0 / 4294967296.0, player.viewz >> 16, map.sector_at(mo.x, mo.y), map.sectors[map.sector_at(mo.x, mo.y)].lightlevel, r.seen_lines().len());
    write_png(out, &screen, r.playpal());
}
