//! Test harness: renders views of a map to PPM files (`-rendertest <iwad> <map> <outprefix>`).
use super::*;
use crate::info::{GameMode, Info, Version};
use crate::level::Level;
use crate::play::world::*;

fn spawn(w: &mut World, ty: usize, x: Fixed, y: Fixed, angle: Angle, extra_flags: i32) -> u32 {
    let info = w.info.mobjinfo[ty].clone();
    let st = &w.info.states[info.spawnstate as usize];
    let mut m = Mobj::default();
    m.ty = ty;
    m.x = x;
    m.y = y;
    m.angle = angle;
    m.sprite = st.sprite;
    m.frame = st.frame;
    m.state = info.spawnstate;
    m.radius = info.radius;
    m.height = info.height;
    m.flags = info.flags | extra_flags;
    let id = w.mobjs.len() as u32;
    w.mobjs.push(m);
    let sec = w.sector_at(x, y);
    let (f, c) = (w.level.sectors[sec].floorheight, w.level.sectors[sec].ceilingheight);
    let mm = &mut w.mobjs[id as usize];
    mm.floorz = f;
    mm.ceilingz = c;
    mm.z = if mm.flags & MF_SPAWNCEILING != 0 { c - mm.height } else { f };
    w.set_thing_position(id);
    id
}

fn write_ppm(path: &str, screen: &[u8], pal: &[u8]) {
    let mut out = Vec::with_capacity(640 * 400 * 3 + 20);
    out.extend_from_slice(b"P6\n640 400\n255\n");
    for y in 0..400 {
        for x in 0..640 {
            let c = screen[(y / 2) * SCREENWIDTH + x / 2] as usize;
            out.extend_from_slice(&pal[c * 3..c * 3 + 3]);
        }
    }
    if let Err(e) = std::fs::write(path, out) {
        eprintln!("can't write {}: {}", path, e);
    }
}

/// Loads `wad_path`, sets up `map`, renders several views and writes `<out_prefix>_NN.ppm`.
pub fn debug_render(wad_path: &str, map: &str, out_prefix: &str) {
    let mut wad = crate::wad::Wad::default();
    if let Err(e) = wad.add_file(wad_path) {
        crate::fatal(&e);
    }
    let tex = Textures::load(&wad);
    let commercial = wad.check_num("MAP01").is_some();
    let t0 = std::time::Instant::now();
    let mut r = Renderer::new(&wad, &tex, &Info::new());
    eprintln!("renderer init: {:?}", t0.elapsed());
    let mode = if commercial { GameMode::Commercial } else { GameMode::Retail };
    let mut w = World::new(Info::new(), mode, Version::Ultimate);
    w.level = Level::load(&wad, &tex, map);
    w.skyflatnum = tex.flat_num(&wad, "F_SKY1");
    w.skytexture = tex.check_texture(&crate::wad::name8("SKY1")).unwrap_or(0);
    let pal = wad.lump_by_name("PLAYPAL").unwrap_or_else(|| crate::fatal("no PLAYPAL")).to_vec();

    // map things
    let things = w.level.things.clone();
    let mut start = None;
    for t in &things {
        let ty = t.ty as i32;
        let x = (t.x as i32) << FRACBITS;
        let y = (t.y as i32) << FRACBITS;
        let ang = ANG45.wrapping_mul((t.angle as i32 / 45) as u32);
        if ty == 1 {
            start = Some((x, y, ang));
            continue;
        }
        if (2..=4).contains(&ty) || ty == 11 {
            continue;
        }
        if let Some(mt) = w.info.mobjinfo.iter().position(|m| m.doomednum == ty) {
            spawn(&mut w, mt, x, y, ang, 0);
        }
    }
    let (sx, sy, sang) = start.unwrap_or((0, 0, 0));
    let pmo = spawn(&mut w, mt::PLAYER, sx, sy, sang, 0);
    w.mobjs[pmo as usize].player = Some(0);
    w.players[0].mo = Some(pmo);
    w.playeringame[0] = true;
    let floor = w.mobjs[pmo as usize].z;
    w.players[0].viewz = floor + 41 * FRACUNIT;
    let wi = w.info.weapons[1].clone();
    w.players[0].psprites[0] = PspDef { state: Some(wi.readystate), tics: 1, sx: FRACUNIT, sy: 32 * FRACUNIT };

    // fake objects in front of the player: a shadowed demon, a translated player, a barrel
    let fwd = |d: i32, side: i32| -> (Fixed, Fixed) {
        let c = finecosine(fine(sang));
        let s = finesine(fine(sang));
        (sx + fixed_mul(c, d << 16) - fixed_mul(s, side << 16), sy + fixed_mul(s, d << 16) + fixed_mul(c, side << 16))
    };
    let (x, y) = fwd(128, 40);
    spawn(&mut w, mt::SHADOWS, x, y, sang.wrapping_add(ANG180), MF_SHADOW);
    let (x, y) = fwd(160, -40);
    spawn(&mut w, mt::PLAYER, x, y, sang.wrapping_add(ANG180), 1 << MF_TRANSSHIFT);
    let (x, y) = fwd(200, 0);
    spawn(&mut w, mt::BARREL, x, y, 0, 0);

    let mut screen = vec![0u8; SCREENWIDTH * SCREENHEIGHT];
    let mut n = 0;
    let mut shot = |r: &mut Renderer, w: &mut World, x: Fixed, y: Fixed, ang: Angle, blocks: i32, detail: i32, fixed: i32, flash: bool| {
        // move the player's body
        w.unset_thing_position(pmo);
        {
            let m = &mut w.mobjs[pmo as usize];
            m.x = x;
            m.y = y;
            m.angle = ang;
        }
        w.set_thing_position(pmo);
        let sec = w.sector_at(x, y);
        let (f, c) = (w.level.sectors[sec].floorheight, w.level.sectors[sec].ceilingheight);
        w.players[0].viewz = (f + 41 * FRACUNIT).min(c - 4 * FRACUNIT);
        w.players[0].fixedcolormap = fixed;
        w.players[0].psprites[1] = if flash { PspDef { state: Some(wi.flashstate), tics: 1, sx: FRACUNIT, sy: 32 * FRACUNIT } } else { PspDef::default() };
        r.set_view_size(blocks, detail);
        r.apply_view_size();
        // render twice over different fills: pixels that differ were drawn by nothing (HOM)
        let fp = r.fuzzpos;
        screen.iter_mut().for_each(|p| *p = 0);
        r.render_player_view(w, 0, &mut screen);
        let first = screen.clone();
        r.fuzzpos = fp;
        screen.iter_mut().for_each(|p| *p = 176); // bright red: shows pixels nothing drew
        r.render_player_view(w, 0, &mut screen);
        let (vx, vy, vw, vh) = r.view_window();
        let mut undrawn = 0;
        for yy in vy..vy + vh {
            for xx in vx..vx + vw {
                let o = yy as usize * SCREENWIDTH + xx as usize;
                if first[o] != screen[o] {
                    undrawn += 1;
                }
            }
        }
        if undrawn > 0 {
            eprintln!("view {}: {} undrawn pixels", n, undrawn);
        }
        r.draw_view_border(&mut screen);
        let path = format!("{}_{:02}.ppm", out_prefix, n);
        write_ppm(&path, &screen, &pal);
        n += 1;
    };
    shot(&mut r, &mut w, sx, sy, sang, 11, 0, 0, false);
    shot(&mut r, &mut w, sx, sy, sang.wrapping_add(ANG90), 11, 0, 0, true);
    shot(&mut r, &mut w, sx, sy, sang.wrapping_add(ANG180), 9, 0, 0, false);
    shot(&mut r, &mut w, sx, sy, sang.wrapping_add(ANG270), 9, 1, 0, false);
    shot(&mut r, &mut w, sx, sy, sang, 10, 1, 32, false);
    shot(&mut r, &mut w, sx, sy, sang, 6, 0, 0, false);
    // other places: two map things in sky sectors, then things spread over the list
    let k = things.len().max(1);
    let mut places: Vec<(Fixed, Fixed)> = Vec::new();
    for t in &things {
        let (x, y) = ((t.x as i32) << FRACBITS, (t.y as i32) << FRACBITS);
        let sec = w.sector_at(x, y);
        if w.level.sectors[sec].ceilingpic == w.skyflatnum && places.len() < 2 {
            places.push((x, y));
        }
    }
    for frac in [0.2f64, 0.4, 0.6, 0.8] {
        let t = things[((k as f64) * frac) as usize % k];
        places.push(((t.x as i32) << FRACBITS, (t.y as i32) << FRACBITS));
    }
    for (j, &(x, y)) in places.iter().enumerate() {
        for a in 0..2u32 {
            shot(&mut r, &mut w, x, y, ANG45.wrapping_mul(j as u32 * 3 + 1 + a * 4), 11, (j as i32) & 1 & (a as i32), 0, false);
        }
    }
    // the sky texture as composed, 2x scaled into a 320x200 picture
    {
        let mut img = vec![0u8; SCREENWIDTH * SCREENHEIGHT];
        let t = w.skytexture;
        for x in 0..SCREENWIDTH {
            let c = r.gfx.tex_column(t, x as i32);
            for y in 0..128usize.min(SCREENHEIGHT) {
                img[y * SCREENWIDTH + x] = r.gfx.pool[c.ofs as usize + y];
            }
        }
        write_ppm(&format!("{}_sky.ppm", out_prefix), &img, &pal);
    }
    if let Ok(v) = std::env::var("RVIEW") {
        let p: Vec<i64> = v.split_whitespace().map(|t| i64::from_str_radix(t, 16).unwrap()).collect();
        shot(&mut r, &mut w, (p[0] as i32) << 16, (p[1] as i32) << 16, p[2] as u32, 11, 0, 0, false);
        eprintln!("visplanes {} drawsegs {} vissprites {}", r.lastvisplane, r.ds_count, r.num_vissprites);
        return;
    }
    // timing
    r.set_view_size(11, 0);
    w.unset_thing_position(pmo);
    w.mobjs[pmo as usize].x = sx;
    w.mobjs[pmo as usize].y = sy;
    w.set_thing_position(pmo);
    let t0 = std::time::Instant::now();
    let frames = 300;
    for i in 0..frames {
        let m = &mut w.mobjs[pmo as usize];
        m.angle = sang.wrapping_add((i as u32).wrapping_mul(ANG90 / 37));
        r.render_player_view(&w, 0, &mut screen);
    }
    let dt = t0.elapsed();
    eprintln!("{} frames in {:?}: {:.1} fps", frames, dt, frames as f64 / dt.as_secs_f64());
    // stress: the eye at the middle of many wall pieces, moved a little into their front sector
    let mut renders = 0;
    let nsegs = w.level.segs.len();
    let step = (nsegs / 400).max(1);
    let mut i = 0;
    while i < nsegs {
        let sg = w.level.segs[i];
        let mx = sg.v1.x / 2 + sg.v2.x / 2;
        let my = sg.v1.y / 2 + sg.v2.y / 2;
        let na = sg.angle.wrapping_sub(ANG90);
        let x = mx + fixed_mul(finecosine(fine(na)), 24 * FRACUNIT);
        let y = my + fixed_mul(finesine(fine(na)), 24 * FRACUNIT);
        w.unset_thing_position(pmo);
        w.mobjs[pmo as usize].x = x;
        w.mobjs[pmo as usize].y = y;
        w.set_thing_position(pmo);
        let sec = w.sector_at(x, y);
        let (f, c) = (w.level.sectors[sec].floorheight, w.level.sectors[sec].ceilingheight);
        w.players[0].viewz = (f + 41 * FRACUNIT).min(c - 4 * FRACUNIT);
        for a in 0..4u32 {
            w.mobjs[pmo as usize].angle = na.wrapping_add(ANG90.wrapping_mul(a)).wrapping_add(i as u32 * 7919);
            r.set_view_size([11, 10, 9, 5, 3][(i / step + a as usize) % 5], ((i / step) & 1) as i32);
            r.render_player_view(&w, 0, &mut screen);
            renders += 1;
        }
        i += step;
    }
    eprintln!("stress: {} renders ok", renders);
}
