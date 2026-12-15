//! -statedump: every hashed field as JSON (chapter 14), formatted from the state buffers.
use crate::gpu::{self, Gpu};
use std::fmt::Write;

pub fn statedump(g: &Gpu, tic: i32, base: &str) -> Result<(), String> {
    let lay = &g.lay;
    let grab = |b: usize| g.run(&[], 0, &[(b, 0, g.sizes[b])]).pop().unwrap();
    let (gl, mo, th, sp, w, pl) = (grab(gpu::G), grab(gpu::MO), grab(gpu::TH), grab(gpu::SP), grab(gpu::WORLD), grab(gpu::PL));
    let gi = |n: &str| gl[lay.ofs("Globals", n)] as i32;
    let ms = lay.words("Mobj"); let mf = |m: usize, f: &str| mo[m * ms + lay.ofs("Mobj", f)] as i32;
    let func = |t: usize| th[t * 3 + 2] as i32;
    let midx = |m: i32| if m <= 0 || func(m as usize) != 1 { -1 } else { mf(m as usize, "idx") };
    let mut list = vec![]; let mut t = th[1] as usize;
    while t != 0 { list.push(t); t = th[t * 3 + 1] as usize; }
    let mut s = String::new();
    let field = |s: &mut String, first: &mut bool, n: &str, v: String| { if !*first { s.push(','); } *first = false; let _ = write!(s, "\"{n}\":{v}"); };
    let _ = write!(s, "{{\"gametic\":{tic},\"leveltime\":{},\"gameepisode\":{},\"gamemap\":{},\n\"R\":{{\"prndindex\":{}}},\n\"P\":[", gi("leveltime"), gi("gameepisode"), gi("gamemap"), gi("prndindex"));
    let ps = lay.words("Player"); let pig = lay.ofs("Globals", "playeringame");
    for i in 0..4 {
        if i > 0 { s.push(','); }
        let ing = gl[pig + i] != 0;
        let mut f = true; s.push_str("\n{"); field(&mut s, &mut f, "playeringame", ing.to_string());
        if ing {
            let v = |n: &str| { let x = lay.f("Player", n); let o = i * ps + x.ofs; pl[o..o + x.words].iter().map(|&x| x as i32).collect::<Vec<_>>() };
            let m = v("mo")[0];
            field(&mut s, &mut f, "playerstate", v("playerstate")[0].to_string()); field(&mut s, &mut f, "mo", midx(m).to_string());
            for k in ["x", "y", "z"] { field(&mut s, &mut f, &format!("mo.{k}"), mf(m as usize, k).to_string()); }
            field(&mut s, &mut f, "mo.angle", (mf(m as usize, "angle") as u32).to_string());
            for k in ["momx", "momy", "momz"] { field(&mut s, &mut f, &format!("mo.{k}"), mf(m as usize, k).to_string()); }
            for k in ["viewz", "viewheight", "deltaviewheight", "bob", "health", "armorpoints", "armortype", "readyweapon", "pendingweapon", "ammo", "maxammo", "weaponowned", "cards", "powers",
                "backpack", "killcount", "itemcount", "secretcount", "damagecount", "bonuscount", "extralight", "fixedcolormap", "refire", "attackdown", "usedown", "cheats"] {
                let x = v(k); field(&mut s, &mut f, k, if x.len() == 1 { x[0].to_string() } else { format!("{x:?}") });
            }
            field(&mut s, &mut f, "attacker", midx(v("attacker")[0]).to_string());
            let p = v("psp");
            for k in 0..2 { for (j, n) in ["state", "tics", "sx", "sy"].iter().enumerate() { field(&mut s, &mut f, &format!("psprites[{k}].{n}"), p[k * 4 + j].to_string()); } }
        }
        s.push('}');
    }
    s.push_str("],\n\"M\":[");
    let mut first = true;
    for &t in list.iter().filter(|&&t| func(t) == 1) {
        s.push_str(if first { "\n{" } else { ",\n{" }); first = false; let mut f = true;
        for (n, k) in [("type", "ty"), ("x", "x"), ("y", "y"), ("z", "z"), ("angle", "angle"), ("momx", "momx"), ("momy", "momy"), ("momz", "momz"), ("floorz", "floorz"), ("ceilingz", "ceilingz"),
            ("radius", "radius"), ("height", "height"), ("health", "health"), ("state", "state"), ("tics", "tics"), ("sprite", "sprite"), ("frame", "frame"), ("flags", "flags"), ("movedir", "movedir"),
            ("movecount", "movecount"), ("reactiontime", "reactiontime"), ("threshold", "threshold"), ("lastlook", "lastlook")] {
            field(&mut s, &mut f, n, if n == "angle" { (mf(t, k) as u32).to_string() } else { mf(t, k).to_string() });
        }
        field(&mut s, &mut f, "target", midx(mf(t, "tgt")).to_string()); field(&mut s, &mut f, "tracer", midx(mf(t, "tracer")).to_string());
        field(&mut s, &mut f, "player", (mf(t, "player") - 1).to_string()); s.push('}');
    }
    s.push_str("],\n\"S\":[");
    let rec = |arr: &str, st: &str, i: usize, f: &str| w[lay.ofs("World", arr) + i * lay.words(st) + lay.ofs(st, f)] as i32;
    for i in 0..gi("numsectors") as usize {
        s.push_str(if i == 0 { "\n{" } else { ",\n{" }); let mut f = true;
        for k in ["floorheight", "ceilingheight", "lightlevel", "special", "tag", "floorpic", "ceilingpic"] { field(&mut s, &mut f, k, rec("sectors", "Sector", i, k).to_string()); }
        field(&mut s, &mut f, "specialdata", (rec("sectors", "Sector", i, "specialdata") != 0).to_string());
        field(&mut s, &mut f, "soundtraversed", rec("sectors", "Sector", i, "soundtraversed").to_string());
        field(&mut s, &mut f, "soundtarget", midx(rec("sectors", "Sector", i, "soundtarget")).to_string()); s.push('}');
    }
    s.push_str("],\n\"L\":{\"lines\":[");
    for i in 0..gi("numlines") as usize { let _ = write!(s, "{}{{\"special\":{},\"flags\":{}}}", if i == 0 { "\n" } else { ",\n" }, rec("lines", "Line", i, "special"), rec("lines", "Line", i, "flags") & !0x100); }
    s.push_str("],\n\"sides\":[");
    for i in 0..gi("numsides") as usize {
        s.push_str(if i == 0 { "\n{" } else { ",\n{" }); let mut f = true;
        for k in ["textureoffset", "rowoffset", "toptexture", "bottomtexture", "midtexture"] { field(&mut s, &mut f, k, rec("sides", "Side", i, k).to_string()); }
        s.push('}');
    }
    s.push_str("]},\n\"T\":[");
    let mut first = true;
    for &t in list.iter().filter(|&&t| t >= 8192 && func(t) != -1) {
        let i = t - 8192; let v = |f: &str| sp[i * lay.words("Special") + lay.ofs("Special", f)] as i32;
        s.push_str(if first { "\n{" } else { ",\n{" }); first = false; let mut f = true;
        let kind = v("kind") - 1; field(&mut s, &mut f, "kind", kind.to_string());
        let names: &[&str] = match kind {
            1 => &["type", "sector", "topheight", "speed", "direction", "topwait", "topcountdown"],
            2 => &["type", "crush", "sector", "direction", "newspecial", "texture", "floordestheight", "speed"],
            3 => &["type", "sector", "bottomheight", "topheight", "speed", "crush", "direction", "tag", "olddirection"],
            4 => &["sector", "speed", "low", "high", "wait", "count", "status", "oldstatus", "crush", "tag", "type"],
            5 => &["sector", "count", "maxlight", "minlight", "maxtime", "mintime"], 6 => &["sector", "count", "minlight", "maxlight", "darktime", "brighttime"],
            7 => &["sector", "minlight", "maxlight", "direction"], _ => &["sector", "count", "maxlight", "minlight"],
        };
        for n in names { field(&mut s, &mut f, n, v(match *n { "type" => "ty", "floordestheight" => "dest", x => x }).to_string()); }
        s.push('}');
    }
    let _ = write!(s, "],\n\"numspechit\":{}}}\n", gi("numspechit"));
    let p = format!("{base}.{tic}.json");
    std::fs::write(&p, s).map_err(|e| format!("{p}: {e}"))
}
