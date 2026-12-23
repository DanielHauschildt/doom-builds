//! Loading a map and placing its things (chapter 03 §2-3, chapter 04 §5).
#![allow(dead_code)]
use super::defs::*;
use super::*;
use crate::assets::Assets;
use crate::wad::{name_from_bytes, rd_i16, rd_u16, Wad};

impl Game {
    pub fn map_name(&self) -> String {
        if self.doom2 {
            format!("MAP{:02}", self.gamemap)
        } else {
            format!("E{}M{}", self.gameepisode, self.gamemap)
        }
    }

    /// Chapter 03 §3 with the kart changes of the variant §2.1.
    pub fn setup_level(&mut self, wad: &Wad, assets: &Assets) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        for p in self.players.iter_mut() {
            p.killcount = 0;
            p.itemcount = 0;
            p.secretcount = 0;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.sound_level_start(wad);
        self.mobjs.clear();
        self.thinkers.clear();
        let name = self.map_name();
        let lumpnum = match wad.check_num(&name) {
            Some(l) => l,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        };
        self.leveltime = 0;
        self.load_vertexes(wad.lump(lumpnum + 4));
        self.load_sectors(wad, assets, wad.lump(lumpnum + 8));
        self.load_sides(assets, wad.lump(lumpnum + 3));
        self.load_lines(wad.lump(lumpnum + 2));
        self.load_subsectors(wad.lump(lumpnum + 6));
        self.load_nodes(wad.lump(lumpnum + 7));
        self.load_segs(wad.lump(lumpnum + 5));
        self.load_blockmap(wad.lump(lumpnum + 10));
        self.group_lines();
        self.load_reject(wad.lump(lumpnum + 9));
        self.bodyque.clear();
        self.deathmatchstarts.clear();
        self.playerstarts = [None; 4];
        self.load_things(wad.lump(lumpnum + 1));
        // kart: no bodies at starts, also not in deathmatch
        if self.playerstarts[0].is_none() {
            crate::fatal("P_SetupLevel: missing start of player 0");
        }
        self.itemrespawnque.clear();
        self.spawn_specials();
        // the variant §2.1 steps 1-3
        self.kart_open_doors();
        self.kart_build_course();
        self.kart_fill_grid();
    }

    fn load_vertexes(&mut self, b: &[u8]) {
        let n = b.len() / 4;
        self.vertexes = (0..n)
            .map(|i| ((rd_i16(b, i * 4) as i32) << 16, (rd_i16(b, i * 4 + 2) as i32) << 16))
            .collect();
    }

    fn load_sectors(&mut self, wad: &Wad, assets: &Assets, b: &[u8]) {
        let n = b.len() / 26;
        self.sectors = (0..n)
            .map(|i| {
                let o = i * 26;
                let fname = crate::wad::name_str(&name_from_bytes(&b[o + 4..o + 12]));
                let cname = crate::wad::name_str(&name_from_bytes(&b[o + 12..o + 20]));
                Sector {
                    floorheight: (rd_i16(b, o) as i32) << 16,
                    ceilingheight: (rd_i16(b, o + 2) as i32) << 16,
                    floorpic: assets.flat_num(wad, &fname),
                    ceilingpic: assets.flat_num(wad, &cname),
                    lightlevel: rd_i16(b, o + 20) as i32,
                    special: rd_i16(b, o + 22) as i32,
                    tag: rd_i16(b, o + 24) as i32,
                    thinglist: NONE,
                    ..Default::default()
                }
            })
            .collect();
    }

    fn load_sides(&mut self, assets: &Assets, b: &[u8]) {
        let n = b.len() / 30;
        self.sides = (0..n)
            .map(|i| {
                let o = i * 30;
                Side {
                    textureoffset: (rd_i16(b, o) as i32) << 16,
                    rowoffset: (rd_i16(b, o + 2) as i32) << 16,
                    toptexture: assets.texture_num(&name_from_bytes(&b[o + 4..o + 12])),
                    bottomtexture: assets.texture_num(&name_from_bytes(&b[o + 12..o + 20])),
                    midtexture: assets.texture_num(&name_from_bytes(&b[o + 20..o + 28])),
                    sector: rd_i16(b, o + 28) as u16 as usize,
                }
            })
            .collect();
    }

    fn load_lines(&mut self, b: &[u8]) {
        let n = b.len() / 14;
        let mut lines = Vec::with_capacity(n);
        for i in 0..n {
            let o = i * 14;
            let v1 = self.vertexes[rd_u16(b, o) as usize];
            let v2 = self.vertexes[rd_u16(b, o + 2) as usize];
            let dx = v2.0.wrapping_sub(v1.0);
            let dy = v2.1.wrapping_sub(v1.1);
            let slopetype = if dx == 0 {
                Slope::Vertical
            } else if dy == 0 {
                Slope::Horizontal
            } else if crate::fixed::fixed_div(dy, dx) > 0 {
                Slope::Positive
            } else {
                Slope::Negative
            };
            let s0 = rd_i16(b, o + 10) as i32;
            let s1 = rd_i16(b, o + 12) as i32;
            let s0 = if s0 == -1 { -1 } else { s0 as u16 as i32 };
            let s1 = if s1 == -1 { -1 } else { s1 as u16 as i32 };
            if s0 < 0 || s0 as usize >= self.sides.len() {
                crate::fatal("P_LoadLineDefs: line without front side");
            }
            let frontsector = self.sides[s0 as usize].sector;
            let backsector = if s1 >= 0 && (s1 as usize) < self.sides.len() { Some(self.sides[s1 as usize].sector) } else { None };
            lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: rd_i16(b, o + 4) as u16 as i32,
                special: rd_i16(b, o + 6) as i32,
                tag: rd_i16(b, o + 8) as i32,
                sidenum: [s0, s1],
                bbox: [v1.1.max(v2.1), v1.1.min(v2.1), v1.0.min(v2.0), v1.0.max(v2.0)],
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        self.lines = lines;
    }

    fn load_subsectors(&mut self, b: &[u8]) {
        let n = b.len() / 4;
        self.subsectors = (0..n)
            .map(|i| Subsector { sector: 0, numlines: rd_u16(b, i * 4) as usize, firstline: rd_u16(b, i * 4 + 2) as usize })
            .collect();
    }

    fn load_nodes(&mut self, b: &[u8]) {
        let n = b.len() / 28;
        self.nodes = (0..n)
            .map(|i| {
                let o = i * 28;
                let mut bbox = [[0; 4]; 2];
                for j in 0..2 {
                    for k in 0..4 {
                        bbox[j][k] = (rd_i16(b, o + 8 + j * 8 + k * 2) as i32) << 16;
                    }
                }
                Node {
                    x: (rd_i16(b, o) as i32) << 16,
                    y: (rd_i16(b, o + 2) as i32) << 16,
                    dx: (rd_i16(b, o + 4) as i32) << 16,
                    dy: (rd_i16(b, o + 6) as i32) << 16,
                    bbox,
                    children: [rd_u16(b, o + 24), rd_u16(b, o + 26)],
                }
            })
            .collect();
    }

    fn load_segs(&mut self, b: &[u8]) {
        let n = b.len() / 12;
        let mut segs = Vec::with_capacity(n);
        for i in 0..n {
            let o = i * 12;
            let linedef = rd_u16(b, o + 6) as usize;
            let side = rd_i16(b, o + 8) as usize & 1;
            let ldef = &self.lines[linedef];
            let sidenum = ldef.sidenum[side];
            if sidenum < 0 {
                crate::fatal("P_LoadSegs: seg on a missing side");
            }
            let frontsector = self.sides[sidenum as usize].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let other = ldef.sidenum[side ^ 1];
                if other >= 0 { Some(self.sides[other as usize].sector) } else { None }
            } else {
                None
            };
            segs.push(Seg {
                v1: self.vertexes[rd_u16(b, o) as usize],
                v2: self.vertexes[rd_u16(b, o + 2) as usize],
                angle: (rd_i16(b, o + 4) as i32 as u32) << 16,
                linedef,
                side,
                sidedef: sidenum as usize,
                frontsector,
                backsector,
                offset: (rd_i16(b, o + 10) as i32) << 16,
            });
        }
        self.segs = segs;
        for ss in self.subsectors.iter_mut() {
            if ss.firstline < self.segs.len() {
                ss.sector = self.segs[ss.firstline].frontsector;
            }
        }
    }

    fn load_blockmap(&mut self, b: &[u8]) {
        let n = b.len() / 2;
        self.blockmap = (0..n).map(|i| rd_i16(b, i * 2)).collect();
        if self.blockmap.len() < 4 {
            self.blockmap = vec![0, 0, 0, 0];
        }
        self.bmaporgx = (self.blockmap[0] as i32) << 16;
        self.bmaporgy = (self.blockmap[1] as i32) << 16;
        self.bmapwidth = self.blockmap[2] as i32;
        self.bmapheight = self.blockmap[3] as i32;
        self.blocklinks = vec![NONE; (self.bmapwidth.max(0) * self.bmapheight.max(0)) as usize];
    }

    fn load_reject(&mut self, b: &[u8]) {
        let ns = self.sectors.len();
        let need = (ns * ns + 7) / 8;
        let mut r = b.to_vec();
        if r.len() < need {
            let mut pad = Vec::new();
            let v = 4 * self.linebuffer.len() as u32 + 24;
            pad.extend_from_slice(&v.to_le_bytes());
            pad.extend_from_slice(&0u32.to_le_bytes());
            pad.extend_from_slice(&[50, 0, 0, 0]);
            pad.extend_from_slice(&[0x11, 0x4A, 0x1D, 0]);
            let mut k = 0;
            while r.len() < need {
                r.push(if k < pad.len() { pad[k] } else { 0 });
                k += 1;
            }
        }
        self.reject = r;
    }

    fn group_lines(&mut self) {
        let ns = self.sectors.len();
        let mut lists: Vec<Vec<usize>> = vec![Vec::new(); ns];
        for (i, l) in self.lines.iter().enumerate() {
            lists[l.frontsector].push(i);
            if let Some(b) = l.backsector {
                if b != l.frontsector {
                    lists[b].push(i);
                }
            }
        }
        self.linebuffer.clear();
        for s in 0..ns {
            let start = self.linebuffer.len();
            self.linebuffer.extend_from_slice(&lists[s]);
            self.sectors[s].linestart = start;
            self.sectors[s].linecount = lists[s].len();
            // bounding box with the "only otherwise" quirk
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN]; // top, bottom, left, right
            for &li in &lists[s] {
                let l = &self.lines[li];
                for v in [l.v1, l.v2] {
                    if v.0 < bbox[BOXLEFT] {
                        bbox[BOXLEFT] = v.0;
                    } else if v.0 > bbox[BOXRIGHT] {
                        bbox[BOXRIGHT] = v.0;
                    }
                    if v.1 < bbox[BOXBOTTOM] {
                        bbox[BOXBOTTOM] = v.1;
                    } else if v.1 > bbox[BOXTOP] {
                        bbox[BOXTOP] = v.1;
                    }
                }
            }
            let sec = &mut self.sectors[s];
            if lists[s].is_empty() {
                sec.soundorg = (0, 0);
            } else {
                sec.soundorg = (bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2, bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2);
            }
            let mut b = bbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
            b = if b >= self.bmapheight { self.bmapheight - 1 } else { b };
            sec.blockbox[BOXTOP] = b;
            let mut b = bbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
            b = if b < 0 { 0 } else { b };
            sec.blockbox[BOXBOTTOM] = b;
            let mut b = bbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
            b = if b >= self.bmapwidth { self.bmapwidth - 1 } else { b };
            sec.blockbox[BOXRIGHT] = b;
            let mut b = bbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
            b = if b < 0 { 0 } else { b };
            sec.blockbox[BOXLEFT] = b;
        }
    }

    pub fn sector_lines(&self, s: usize) -> &[usize] {
        let sec = &self.sectors[s];
        &self.linebuffer[sec.linestart..sec.linestart + sec.linecount]
    }

    fn load_things(&mut self, b: &[u8]) {
        let n = b.len() / 10;
        self.mapthings.clear();
        for i in 0..n {
            let o = i * 10;
            let mt = MapThing {
                x: rd_i16(b, o),
                y: rd_i16(b, o + 2),
                angle: rd_i16(b, o + 4),
                ty: rd_i16(b, o + 6),
                options: rd_i16(b, o + 8),
            };
            self.mapthings.push(mt);
        }
        let things = self.mapthings.clone();
        for mt in things {
            if !self.doom2 && [64, 65, 66, 67, 68, 69, 71, 84, 88, 89].contains(&(mt.ty as i32)) {
                break;
            }
            self.spawn_map_thing(mt);
        }
    }

    /// Chapter 04 §5.2 with the variant's changes (§2.1).
    fn spawn_map_thing(&mut self, mt: MapThing) {
        let ty = mt.ty as i32;
        if ty == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(mt);
            }
            return;
        }
        if ty <= 0 {
            return;
        }
        if ty <= 4 {
            self.playerstarts[(ty - 1) as usize] = Some(mt);
            return;
        }
        if !self.netgame && (mt.options & 16) != 0 {
            return;
        }
        let bit: i32 = if self.gameskill == -1 {
            1 << 30
        } else if self.gameskill == 4 {
            4
        } else if self.gameskill >= 3 {
            4
        } else if self.gameskill == 2 {
            2
        } else {
            1
        };
        let bit = if self.gameskill == 0 || self.gameskill == 1 { 1 } else { bit };
        if (mt.options as i32) & bit == 0 {
            return;
        }
        let i = match self.info.mobjinfo.iter().position(|m| m.doomednum == ty) {
            Some(i) => i,
            None => crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", ty, mt.x, mt.y)),
        };
        if self.deathmatch != 0 && self.info.mobjinfo[i].flags & MF_NOTDMATCH != 0 {
            return;
        }
        let fl = self.info.mobjinfo[i].flags;
        // variant: no monsters, no lost souls, no Icon parts
        if fl & MF_COUNTKILL != 0 || i == MT_SKULL || i == MT_BOSSBRAIN || i == MT_BOSSSPIT || i == MT_BOSSTARGET {
            return;
        }
        let ty_spawn = if fl & MF_PICKUP != 0 { MT_MISC71_BACKPACK } else { i };
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let z = if self.info.mobjinfo[ty_spawn].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, ty_spawn);
        self.mo_mut(mo).spawnpoint = mt;
        if self.mo(mo).tics > 0 {
            let r = self.p_random();
            let t = self.mo(mo).tics;
            self.mo_mut(mo).tics = 1 + (r % t);
        }
        let f = self.mo(mo).flags;
        if f & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if f & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        self.mo_mut(mo).angle = ((mt.angle as i32 / 45) as u32).wrapping_mul(crate::fixed::ANG45);
        if mt.options & 8 != 0 {
            self.mo_mut(mo).flags |= MF_AMBUSH;
        }
    }
}
