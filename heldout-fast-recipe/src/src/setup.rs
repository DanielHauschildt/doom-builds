// Loading textures and levels (chapter 03).
use crate::data::*;
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::wad::*;

pub fn init_textures(g: &mut G) {
    // PNAMES
    let pn = g.wad.lump_by_name("PNAMES").to_vec();
    let n = rd32(&pn, 0).max(0) as usize;
    g.pnames.clear();
    for i in 0..n {
        let o = 4 + i * 8;
        if o + 8 > pn.len() {
            break;
        }
        let name = name_from_bytes(&pn[o..o + 8]);
        g.pnames.push(g.wad.check_num8(&name));
    }
    g.textures.clear();
    for lname in ["TEXTURE1", "TEXTURE2"] {
        let ln = match g.wad.check_num(lname) {
            Some(l) => l,
            None => {
                if lname == "TEXTURE1" {
                    crate::fatal("W_GetNumForName: TEXTURE1 not found!");
                }
                continue;
            }
        };
        let d = g.wad.lump(ln).to_vec();
        let count = rd32(&d, 0).max(0) as usize;
        for i in 0..count {
            let off = rd32(&d, 4 + 4 * i);
            if off < 0 || off as usize > d.len() {
                crate::fatal("R_InitTextures: bad texture directory");
            }
            let o = off as usize;
            let name = name_from_bytes(&d[o..o + 8]);
            let width = rd16(&d, o + 12) as i32;
            let height = rd16(&d, o + 14) as i32;
            let pc = rd16(&d, o + 20).max(0) as usize;
            let mut patches = Vec::with_capacity(pc);
            for j in 0..pc {
                let po = o + 22 + 10 * j;
                let ox = rd16(&d, po) as i32;
                let oy = rd16(&d, po + 2) as i32;
                let pi = rd16(&d, po + 4) as i32;
                if pi < 0 || pi as usize >= g.pnames.len() || g.pnames[pi as usize].is_none() {
                    crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&name)));
                }
                patches.push((ox, oy, pi));
            }
            g.textures.push(TexDef { name, width, height, patches });
        }
    }
    g.texturetranslation = (0..g.textures.len() as i32 + 1).collect();
    // flats
    let fs = g.wad.get_num("F_START") as i32;
    let fe = g.wad.get_num("F_END") as i32;
    g.firstflat = fs + 1;
    g.numflats = (fe - 1) - g.firstflat + 1;
    g.flattranslation = (0..g.numflats + 1).collect();
}

pub fn setup_level(g: &mut G) {
    g.totalkills = 0;
    g.totalitems = 0;
    g.totalsecret = 0;
    g.wminfo.maxfrags = 0;
    g.wminfo.partime = 180;
    for i in 0..MAXPLAYERS {
        g.players[i].killcount = 0;
        g.players[i].secretcount = 0;
        g.players[i].itemcount = 0;
    }
    let cp = g.consoleplayer;
    g.players[cp].viewz = 1;
    g.sound_start_level();
    // free everything
    g.mobjs.clear();
    g.thinkers.clear();
    g.thinkers_removed = 0;
    g.movers.clear();
    for i in 0..MAXPLAYERS {
        // references into the old level are gone
        g.players[i].attacker = NONE;
        g.players[i].mo = NONE;
    }
    g.soundtarget = NONE;
    g.braintargets.clear();
    g.braintargeton = 0;
    let lumpname = if g.commercial {
        format!("MAP{:02}", g.gamemap)
    } else {
        format!("E{}M{}", g.gameepisode, g.gamemap)
    };
    let lumpnum = match g.wad.check_num(&lumpname) {
        Some(n) => n,
        None => crate::fatal(&format!("W_GetNumForName: {} not found!", lumpname)),
    };
    g.leveltime = 0;
    load_blockmap(g, lumpnum + 10);
    load_vertexes(g, lumpnum + 4);
    load_sectors(g, lumpnum + 8);
    load_sidedefs(g, lumpnum + 3);
    load_linedefs(g, lumpnum + 2);
    load_subsectors(g, lumpnum + 6);
    load_nodes(g, lumpnum + 7);
    build_sspaths(g);
    load_segs(g, lumpnum + 5);
    group_lines(g);
    load_reject(g, lumpnum + 9);
    g.bodyqueslot = 0;
    g.deathmatchstarts.clear();
    load_things(g, lumpnum + 1);
    if g.deathmatch != 0 {
        for i in 0..MAXPLAYERS {
            if g.playeringame[i] {
                g.players[i].mo = NONE;
                g.deathmatch_spawn_player(i);
            }
        }
    } else {
        for i in 0..MAXPLAYERS {
            if g.playeringame[i] && g.players[i].mo == NONE {
                crate::fatal(&format!("P_SetupLevel: missing player {} start", i + 1));
            }
        }
    }
    g.iquehead = 0;
    g.iquetail = 0;
    g.spawn_specials();
}

fn load_vertexes(g: &mut G, l: usize) {
    let d = g.wad.lump(l);
    let n = d.len() / 4;
    g.vertexes = (0..n)
        .map(|i| Vertex { x: (rd16(d, i * 4) as i32) << FRACBITS, y: (rd16(d, i * 4 + 2) as i32) << FRACBITS })
        .collect();
}

fn load_sectors(g: &mut G, l: usize) {
    let d = g.wad.lump(l).to_vec();
    let n = d.len() / 26;
    let mut v = Vec::with_capacity(n + 1);
    for i in 0..n {
        let o = i * 26;
        let fl = name_from_bytes(&d[o + 4..o + 12]);
        let cl = name_from_bytes(&d[o + 12..o + 20]);
        v.push(Sector {
            floorheight: (rd16(&d, o) as i32) << FRACBITS,
            ceilingheight: (rd16(&d, o + 2) as i32) << FRACBITS,
            floorpic: g.flat_num_for_name(&name_str(&fl)),
            ceilingpic: g.flat_num_for_name(&name_str(&cl)),
            lightlevel: rd16(&d, o + 20),
            special: rd16(&d, o + 22),
            tag: rd16(&d, o + 24),
            soundtraversed: 0,
            soundtarget: NONE,
            blockbox: [0; 4],
            soundorg_x: 0,
            soundorg_y: 0,
            validcount: 0,
            thinglist: NONE,
            specialdata: NONE,
            linecount: 0,
            lines: 0,
        });
    }
    g.numsectors = n;
    // made-up sector for two-sided segs without a back side (chapter 03 §2.5)
    v.push(Sector {
        floorheight: 1675863,
        ceilingheight: 7341812,
        thinglist: NONE,
        soundtarget: NONE,
        specialdata: NONE,
        ..Default::default()
    });
    g.sectors = v;
}

fn load_sidedefs(g: &mut G, l: usize) {
    let d = g.wad.lump(l).to_vec();
    let n = d.len() / 30;
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let o = i * 30;
        let top = name_from_bytes(&d[o + 4..o + 12]);
        let bot = name_from_bytes(&d[o + 12..o + 20]);
        let mid = name_from_bytes(&d[o + 20..o + 28]);
        v.push(Side {
            textureoffset: (rd16(&d, o) as i32) << FRACBITS,
            rowoffset: (rd16(&d, o + 2) as i32) << FRACBITS,
            toptexture: g.texture_num_for_name(&top) as i16,
            bottomtexture: g.texture_num_for_name(&bot) as i16,
            midtexture: g.texture_num_for_name(&mid) as i16,
            sector: rd16(&d, o + 28) as u16 as u32,
        });
    }
    g.sides = v;
}

fn load_linedefs(g: &mut G, l: usize) {
    let d = g.wad.lump(l).to_vec();
    let n = d.len() / 14;
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let o = i * 14;
        let v1 = g.vertexes[rd16(&d, o) as u16 as usize];
        let v2 = g.vertexes[rd16(&d, o + 2) as u16 as usize];
        let dx = v2.x.wrapping_sub(v1.x);
        let dy = v2.y.wrapping_sub(v1.y);
        let slopetype = if dx == 0 {
            ST_VERTICAL
        } else if dy == 0 {
            ST_HORIZONTAL
        } else if fdiv(dy, dx) > 0 {
            ST_POSITIVE
        } else {
            ST_NEGATIVE
        };
        let s0 = rd16(&d, o + 10) as i32;
        let s1 = rd16(&d, o + 12) as i32;
        let mut bbox = [0; 4];
        if v1.x < v2.x {
            bbox[BOXLEFT] = v1.x;
            bbox[BOXRIGHT] = v2.x;
        } else {
            bbox[BOXLEFT] = v2.x;
            bbox[BOXRIGHT] = v1.x;
        }
        if v1.y < v2.y {
            bbox[BOXBOTTOM] = v1.y;
            bbox[BOXTOP] = v2.y;
        } else {
            bbox[BOXBOTTOM] = v2.y;
            bbox[BOXTOP] = v1.y;
        }
        if s0 == -1 {
            crate::fatal(&format!("line {} has no front side", i));
        }
        let frontsector = g.sides[s0 as u16 as usize].sector;
        let backsector = if s1 != -1 { g.sides[s1 as u16 as usize].sector } else { NONE };
        v.push(Line {
            v1,
            v2,
            dx,
            dy,
            flags: rd16(&d, o + 4),
            special: rd16(&d, o + 6),
            tag: rd16(&d, o + 8),
            sidenum: [s0, s1],
            bbox,
            slopetype,
            frontsector,
            backsector,
            validcount: 0,
        });
    }
    g.lines = v;
}

fn load_subsectors(g: &mut G, l: usize) {
    let d = g.wad.lump(l);
    let n = d.len() / 4;
    g.subsectors = (0..n)
        .map(|i| Subsector { sector: 0, numlines: rdu16(d, i * 4) as u32, firstline: rdu16(d, i * 4 + 2) as u32 })
        .collect();
}

/// The path of every subsector in the node tree, deepest node first: lets point_in_subsector_hint check quickly
/// whether a point lies in a given subsector, with exactly the side tests the walk from the root would make.
fn build_sspaths(g: &mut G) {
    let nss = g.subsectors.len();
    g.sspath.clear();
    g.sspath_at = vec![(0, 0); nss];
    if g.nodes.is_empty() || g.nodes.len() >= NF_SUBSECTOR as usize {
        return;
    }
    // depth-first walk; a node already on the stack is not entered again
    let mut path: Vec<u16> = Vec::new();
    let mut onpath = vec![false; g.nodes.len()];
    fn walk(g: &mut G, n: u16, path: &mut Vec<u16>, onpath: &mut Vec<bool>, nss: usize) {
        for side in 0..2u16 {
            let c = g.nodes[n as usize].children[side as usize];
            path.push(n | (side << 15));
            if c & NF_SUBSECTOR != 0 {
                let ss = (c & !NF_SUBSECTOR) as usize;
                if ss < nss {
                    let start = g.sspath.len() as u32;
                    g.sspath.extend(path.iter().rev());
                    g.sspath_at[ss] = (start, path.len() as u32);
                }
            } else if (c as usize) < g.nodes.len() && !onpath[c as usize] && path.len() < 4096 {
                onpath[c as usize] = true;
                walk(g, c, path, onpath, nss);
                onpath[c as usize] = false;
            }
            path.pop();
        }
    }
    let root = (g.nodes.len() - 1) as u16;
    onpath[root as usize] = true;
    walk(g, root, &mut path, &mut onpath, nss);
}

fn load_nodes(g: &mut G, l: usize) {
    let d = g.wad.lump(l);
    let n = d.len() / 28;
    g.nodes = (0..n)
        .map(|i| {
            let o = i * 28;
            let mut bbox = [[0; 4]; 2];
            for j in 0..2 {
                for k in 0..4 {
                    bbox[j][k] = (rd16(d, o + 8 + j * 8 + k * 2) as i32) << FRACBITS;
                }
            }
            Node {
                x: (rd16(d, o) as i32) << FRACBITS,
                y: (rd16(d, o + 2) as i32) << FRACBITS,
                dx: (rd16(d, o + 4) as i32) << FRACBITS,
                dy: (rd16(d, o + 6) as i32) << FRACBITS,
                bbox,
                children: [rdu16(d, o + 24), rdu16(d, o + 26)],
            }
        })
        .collect();
}

fn load_segs(g: &mut G, l: usize) {
    let d = g.wad.lump(l).to_vec();
    let n = d.len() / 12;
    let fake = g.numsectors as u32;
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let o = i * 12;
        let linedef = rd16(&d, o + 6) as u16 as usize;
        let ld = &g.lines[linedef];
        let side = rd16(&d, o + 8) as usize & 1;
        let sidenum = ld.sidenum[side];
        if sidenum == -1 {
            crate::fatal(&format!("seg {} refers to a missing side", i));
        }
        let frontsector = g.sides[sidenum as u16 as usize].sector;
        let backsector = if ld.flags & ML_TWOSIDED != 0 {
            let other = ld.sidenum[side ^ 1];
            if other == -1 { fake } else { g.sides[other as u16 as usize].sector }
        } else {
            NONE
        };
        v.push(Seg {
            v1: g.vertexes[rd16(&d, o) as u16 as usize],
            v2: g.vertexes[rd16(&d, o + 2) as u16 as usize],
            angle: ((rd16(&d, o + 4) as i32) << 16) as u32,
            linedef: linedef as u32,
            offset: (rd16(&d, o + 10) as i32) << 16,
            sidedef: sidenum as u16 as u32,
            frontsector,
            backsector,
        });
    }
    g.segs = v;
}

fn load_blockmap(g: &mut G, l: usize) {
    let d = g.wad.lump(l);
    let n = d.len() / 2;
    g.blockmaplump = (0..n).map(|i| rd16(d, i * 2)).collect();
    g.bmaporgx = (g.blockmaplump[0] as i32) << FRACBITS;
    g.bmaporgy = (g.blockmaplump[1] as i32) << FRACBITS;
    g.bmapwidth = g.blockmaplump[2] as i32;
    g.bmapheight = g.blockmaplump[3] as i32;
    let cells = (g.bmapwidth * g.bmapheight).max(0);
    g.blocklinks = vec![NONE; cells as usize];
    g.blocklinks_cells = cells;
}

fn group_lines(g: &mut G) {
    for i in 0..g.subsectors.len() {
        let seg = g.segs[g.subsectors[i].firstline as usize];
        g.subsectors[i].sector = g.sides[seg.sidedef as usize].sector;
    }
    let ns = g.numsectors;
    let mut linebuffer = Vec::new();
    // build line tables for each sector, lines in order of line numbers
    let mut per: Vec<Vec<u32>> = vec![Vec::new(); ns];
    for (li, l) in g.lines.iter().enumerate() {
        per[l.frontsector as usize].push(li as u32);
        if l.backsector != NONE && l.backsector != l.frontsector {
            per[l.backsector as usize].push(li as u32);
        }
    }
    for s in 0..ns {
        let start = linebuffer.len();
        let mut top = i32::MIN;
        let mut right = i32::MIN;
        let mut bottom = i32::MAX;
        let mut left = i32::MAX;
        for &li in per[s].iter() {
            linebuffer.push(li);
            let l = &g.lines[li as usize];
            for v in [l.v1, l.v2] {
                if v.x < left {
                    left = v.x;
                } else if v.x > right {
                    right = v.x;
                }
                if v.y < bottom {
                    bottom = v.y;
                } else if v.y > top {
                    top = v.y;
                }
            }
        }
        let sec = &mut g.sectors[s];
        sec.lines = start as u32;
        sec.linecount = (linebuffer.len() - start) as i32;
        if sec.linecount == 0 {
            sec.soundorg_x = 0;
            sec.soundorg_y = 0;
        } else {
            sec.soundorg_x = right.wrapping_add(left) / 2;
            sec.soundorg_y = top.wrapping_add(bottom) / 2;
        }
        const MAXRADIUS: i32 = 32 * FRACUNIT;
        let mut b = (top.wrapping_sub(g.bmaporgy).wrapping_add(MAXRADIUS)) >> 23;
        if b >= g.bmapheight {
            b = g.bmapheight - 1;
        }
        sec.blockbox[BOXTOP] = b;
        let mut b = (bottom.wrapping_sub(g.bmaporgy).wrapping_sub(MAXRADIUS)) >> 23;
        if b < 0 {
            b = 0;
        }
        sec.blockbox[BOXBOTTOM] = b;
        let mut b = (right.wrapping_sub(g.bmaporgx).wrapping_add(MAXRADIUS)) >> 23;
        if b >= g.bmapwidth {
            b = g.bmapwidth - 1;
        }
        sec.blockbox[BOXRIGHT] = b;
        let mut b = (left.wrapping_sub(g.bmaporgx).wrapping_sub(MAXRADIUS)) >> 23;
        if b < 0 {
            b = 0;
        }
        sec.blockbox[BOXLEFT] = b;
    }
    g.linebuffer = linebuffer;
}

fn load_reject(g: &mut G, l: usize) {
    let d = g.wad.lump(l);
    let ns = g.numsectors;
    let need = (ns * ns + 7) / 8;
    let mut r = d.to_vec();
    if r.len() < need {
        let mut pad = vec![0u8; 16];
        let v = 24u32.wrapping_add(4u32.wrapping_mul(g.linebuffer.len() as u32));
        pad[0..4].copy_from_slice(&v.to_le_bytes());
        pad[8..12].copy_from_slice(&50u32.to_le_bytes());
        pad[12..16].copy_from_slice(&0x1D4A11u32.to_le_bytes());
        let mut i = 0;
        while r.len() < need {
            r.push(if i < 16 { pad[i] } else { 0 });
            i += 1;
        }
    }
    g.rejectmatrix = r;
}

fn load_things(g: &mut G, l: usize) {
    let d = g.wad.lump(l).to_vec();
    let n = d.len() / 10;
    for i in 0..n {
        let o = i * 10;
        let mt = MapThing {
            x: rd16(&d, o),
            y: rd16(&d, o + 2),
            angle: rd16(&d, o + 4),
            type_: rd16(&d, o + 6),
            options: rd16(&d, o + 8),
        };
        if !g.commercial {
            if matches!(mt.type_, 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84) {
                break;
            }
        }
        spawn_map_thing(g, mt);
    }
}

pub fn spawn_map_thing(g: &mut G, mt: MapThing) {
    if mt.type_ == 11 {
        if g.deathmatchstarts.len() < 10 {
            g.deathmatchstarts.push(mt);
        }
        return;
    }
    if mt.type_ <= 0 {
        return;
    }
    if mt.type_ <= 4 {
        g.playerstarts[(mt.type_ - 1) as usize] = mt;
        if g.deathmatch == 0 {
            g.spawn_player(mt);
        }
        return;
    }
    if !g.netgame && (mt.options & 16) != 0 {
        return;
    }
    let bit: i32 = if g.gameskill == 0 {
        1
    } else if g.gameskill == 4 {
        4
    } else {
        1i32.wrapping_shl(((g.gameskill - 1) & 31) as u32)
    };
    if (mt.options as i32) & bit == 0 {
        return;
    }
    let mut ti = None;
    for (i, mi) in g.t.mobjinfo.iter().enumerate() {
        if mi.doomednum == mt.type_ as i32 {
            ti = Some(i);
            break;
        }
    }
    let ti = match ti {
        Some(t) => t as i32,
        None => crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.type_, mt.x, mt.y)),
    };
    let info = g.t.mobjinfo[ti as usize];
    if g.deathmatch != 0 && info.flags & MF_NOT_IN_DEATHMATCH != 0 {
        return;
    }
    if g.nomonsters && (ti == MT_LOST_SOUL || info.flags & MF_COUNTS_AS_KILL != 0) {
        return;
    }
    let x = (mt.x as i32) << FRACBITS;
    let y = (mt.y as i32) << FRACBITS;
    let z = if info.flags & MF_HANGS_FROM_CEILING != 0 { crate::mobj::ONCEILINGZ } else { crate::mobj::ONFLOORZ };
    let m = g.spawn_mobj(x, y, z, ti);
    g.mobjs[m as usize].spawnpoint = mt;
    let tics = g.mobjs[m as usize].tics;
    if tics > 0 {
        let r = g.rng.p_random();
        g.mobjs[m as usize].tics = 1 + r % tics;
    }
    let fl = g.mobjs[m as usize].flags;
    if fl & MF_COUNTS_AS_KILL != 0 {
        g.totalkills += 1;
    }
    if fl & MF_COUNTS_AS_ITEM != 0 {
        g.totalitems += 1;
    }
    g.mobjs[m as usize].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
    if mt.options & 8 != 0 {
        g.mobjs[m as usize].flags |= MF_AMBUSH;
    }
}
