// Level loading (chapter 03 §2, §3).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;
use crate::mobj::*;

fn rd16(d: &[u8], p: usize) -> i32 {
    ((d[p] as u16) | ((d[p + 1] as u16) << 8)) as i16 as i32
}
fn rdu16(d: &[u8], p: usize) -> u16 {
    (d[p] as u16) | ((d[p + 1] as u16) << 8)
}

impl Game {
    pub fn flat_num_for_name(&self, name: &[u8]) -> i32 {
        let s = crate::wad::name_str(&crate::wad::upper_name(name));
        let i = self.wad.check_num_for_name(&s);
        if i < 0 {
            crate::fatal(&format!("R_FlatNumForName: {} not found", s));
        }
        i - self.firstflat
    }

    pub fn texture_num_for_name(&self, name: &[u8]) -> i32 {
        if name.len() > 0 && name[0] == b'-' {
            return 0;
        }
        let n = crate::wad::upper_name(name);
        match self.texture_lookup(&n) {
            Some(i) => i as i32,
            None => crate::fatal(&format!("R_TextureNumForName: {} not found", crate::wad::name_str(&n))),
        }
    }

    pub fn texture_lookup(&self, n: &[u8; 8]) -> Option<usize> {
        for (i, t) in self.textures.iter().enumerate() {
            if &t.name == n {
                return Some(i);
            }
        }
        None
    }

    pub fn setup_level(&mut self, episode: i32, map: i32) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for i in 0..MAXPLAYERS {
            self.players[i].killcount = 0;
            self.players[i].secretcount = 0;
            self.players[i].itemcount = 0;
        }
        let cp = self.consoleplayer;
        self.players[cp].viewz = 1;
        self.s_start();

        // clear level
        self.mobjs.clear();
        self.thinkers.clear();
        self.ceilings.clear();
        self.doors.clear();
        self.floors.clear();
        self.plats.clear();
        self.lights.clear();
        self.braintargets.clear();
        self.braintargeton = 0;

        let lumpname = if self.gamemode == COMMERCIAL {
            format!("MAP{:02}", map)
        } else {
            format!("E{}M{}", episode, map)
        };
        let lumpnum = self.wad.check_num_for_name(&lumpname);
        if lumpnum < 0 {
            crate::fatal(&format!("W_GetNumForName: {} not found!", lumpname));
        }
        let lumpnum = lumpnum as usize;
        self.leveltime = 0;

        self.load_blockmap(lumpnum + 10);
        self.load_vertexes(lumpnum + 4);
        self.load_sectors(lumpnum + 8);
        self.load_sidedefs(lumpnum + 3);
        self.load_linedefs(lumpnum + 2);
        self.load_subsectors(lumpnum + 6);
        self.load_nodes(lumpnum + 7);
        self.load_segs(lumpnum + 5);
        self.group_lines();
        self.load_reject(lumpnum + 9);

        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        for i in 0..MAXPLAYERS {
            self.players[i].mo = -1;
        }
        self.load_things(lumpnum + 1);
        if self.deathmatch == 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] && self.players[i].mo < 0 {
                    crate::fatal(&format!("P_SetupLevel: missing player {} start", i + 1));
                }
            }
        }

        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = -1;
                    self.deathmatch_spawn_player(i, true);
                }
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.spawn_specials();
        self.r_level_loaded();
    }

    fn load_vertexes(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        let n = d.len() / 4;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            v.push((rd16(d, i * 4) << FRACBITS, rd16(d, i * 4 + 2) << FRACBITS));
        }
        self.vertexes = v;
    }

    fn load_sectors(&mut self, lump: usize) {
        let d = self.wad.lump(lump).to_vec();
        let n = d.len() / 26;
        let mut v = Vec::with_capacity(n + 1);
        for i in 0..n {
            let p = i * 26;
            v.push(Sector {
                floorheight: rd16(&d, p) << FRACBITS,
                ceilingheight: rd16(&d, p + 2) << FRACBITS,
                floorpic: self.flat_num_for_name(&d[p + 4..p + 12]),
                ceilingpic: self.flat_num_for_name(&d[p + 12..p + 20]),
                lightlevel: rd16(&d, p + 20),
                special: rd16(&d, p + 22),
                tag: rd16(&d, p + 24),
                soundtraversed: 0,
                soundtarget: -1,
                blockbox: [0; 4],
                soundorg_x: 0,
                soundorg_y: 0,
                validcount: 0,
                thinglist: -1,
                specialdata: SpecData::None,
                linecount: 0,
                lines: 0,
            });
        }
        self.numsectors = n;
        // made-up sector for two-sided segs without a back side (chapter 03 §2.5)
        v.push(Sector {
            floorheight: 1675863,
            ceilingheight: 7341812,
            floorpic: 0,
            ceilingpic: 0,
            lightlevel: 0,
            special: 0,
            tag: 0,
            soundtraversed: 0,
            soundtarget: -1,
            blockbox: [0; 4],
            soundorg_x: 0,
            soundorg_y: 0,
            validcount: 0,
            thinglist: -1,
            specialdata: SpecData::None,
            linecount: 0,
            lines: 0,
        });
        self.sectors = v;
    }

    fn load_sidedefs(&mut self, lump: usize) {
        let d = self.wad.lump(lump).to_vec();
        let n = d.len() / 30;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let p = i * 30;
            v.push(Side {
                textureoffset: rd16(&d, p) << FRACBITS,
                rowoffset: rd16(&d, p + 2) << FRACBITS,
                toptexture: self.texture_num_for_name(&d[p + 4..p + 12]),
                bottomtexture: self.texture_num_for_name(&d[p + 12..p + 20]),
                midtexture: self.texture_num_for_name(&d[p + 20..p + 28]),
                sector: rd16(&d, p + 28),
            });
        }
        self.sides = v;
    }

    fn load_linedefs(&mut self, lump: usize) {
        let d = self.wad.lump(lump).to_vec();
        let n = d.len() / 14;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let p = i * 14;
            let v1 = rdu16(&d, p) as usize;
            let v2 = rdu16(&d, p + 2) as usize;
            let (x1, y1) = self.vertexes[v1];
            let (x2, y2) = self.vertexes[v2];
            let dx = x2.wrapping_sub(x1);
            let dy = y2.wrapping_sub(y1);
            let slopetype = if dx == 0 {
                ST_VERTICAL
            } else if dy == 0 {
                ST_HORIZONTAL
            } else if fixed_div(dy, dx) > 0 {
                ST_POSITIVE
            } else {
                ST_NEGATIVE
            };
            let mut bbox = [0; 4];
            if x1 < x2 {
                bbox[BOXLEFT] = x1;
                bbox[BOXRIGHT] = x2;
            } else {
                bbox[BOXLEFT] = x2;
                bbox[BOXRIGHT] = x1;
            }
            if y1 < y2 {
                bbox[BOXBOTTOM] = y1;
                bbox[BOXTOP] = y2;
            } else {
                bbox[BOXBOTTOM] = y2;
                bbox[BOXTOP] = y1;
            }
            let s0 = rd16(&d, p + 10);
            let s1 = rd16(&d, p + 12);
            let frontsector = if s0 != -1 { self.sides[s0 as usize].sector } else { -1 };
            if frontsector < 0 {
                crate::fatal(&format!("Line {} has no front sector", i));
            }
            let backsector = if s1 != -1 { self.sides[s1 as usize].sector } else { -1 };
            v.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: rd16(&d, p + 4) & 0xffff,
                special: rd16(&d, p + 6),
                tag: rd16(&d, p + 8),
                sidenum: [s0, s1],
                bbox,
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        self.lines = v;
    }

    fn load_subsectors(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        let n = d.len() / 4;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            v.push(Subsector { sector: 0, numlines: rdu16(d, i * 4) as i32, firstline: rdu16(d, i * 4 + 2) as i32 });
        }
        self.subsectors = v;
    }

    fn load_nodes(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        let n = d.len() / 28;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let p = i * 28;
            let mut bbox = [[0; 4]; 2];
            for j in 0..2 {
                for k in 0..4 {
                    bbox[j][k] = rd16(d, p + 8 + j * 8 + k * 2) << FRACBITS;
                }
            }
            v.push(Node {
                x: rd16(d, p) << FRACBITS,
                y: rd16(d, p + 2) << FRACBITS,
                dx: rd16(d, p + 4) << FRACBITS,
                dy: rd16(d, p + 6) << FRACBITS,
                bbox,
                children: [rdu16(d, p + 24), rdu16(d, p + 26)],
            });
        }
        self.nodes = v;
    }

    fn load_segs(&mut self, lump: usize) {
        let d = self.wad.lump(lump).to_vec();
        let n = d.len() / 12;
        let fake = self.numsectors as i32;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let p = i * 12;
            let linedef = rdu16(&d, p + 6) as usize;
            let side = rd16(&d, p + 8);
            let ldef = &self.lines[linedef];
            let sidenum = ldef.sidenum[(side & 1) as usize];
            if sidenum < 0 {
                crate::fatal(&format!("Seg {} has no side", i));
            }
            let frontsector = self.sides[sidenum as usize].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let other = ldef.sidenum[((side & 1) ^ 1) as usize];
                if other >= 0 { self.sides[other as usize].sector } else { fake }
            } else {
                -1
            };
            v.push(Seg {
                v1: rdu16(&d, p) as usize,
                v2: rdu16(&d, p + 2) as usize,
                angle: ((rd16(&d, p + 4) as u32) << 16),
                linedef,
                offset: rd16(&d, p + 10) << FRACBITS,
                sidedef: sidenum,
                frontsector,
                backsector,
            });
        }
        self.segs = v;
    }

    fn load_blockmap(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        let n = d.len() / 2;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            v.push(rd16(d, i * 2) as i16);
        }
        self.bmaporgx = (v[0] as i32) << FRACBITS;
        self.bmaporgy = (v[1] as i32) << FRACBITS;
        self.bmapwidth = v[2] as i32;
        self.bmapheight = v[3] as i32;
        self.blockmaplump = v;
        let cells = (self.bmapwidth.max(0) * self.bmapheight.max(0)) as usize;
        self.blocklinks = vec![-1; cells];
    }

    fn load_reject(&mut self, lump: usize) {
        let d = self.wad.lump(lump).to_vec();
        let ns = self.numsectors;
        let need = (ns * ns + 7) / 8;
        let mut r = d;
        if r.len() < need {
            let total = self.linebuffer.len() as u32;
            let pad: [u32; 4] = [total.wrapping_mul(4).wrapping_add(24), 0, 50, 0x1D4A11];
            let mut extra: Vec<u8> = Vec::new();
            for w in pad.iter() {
                extra.extend_from_slice(&w.to_le_bytes());
            }
            let mut k = 0;
            while r.len() < need {
                r.push(if k < 16 { extra[k] } else { 0 });
                k += 1;
            }
        }
        self.rejectmatrix = r;
    }

    fn group_lines(&mut self) {
        for i in 0..self.subsectors.len() {
            let seg = &self.segs[self.subsectors[i].firstline as usize];
            self.subsectors[i].sector = self.sides[seg.sidedef as usize].sector;
        }
        let ns = self.numsectors;
        let mut counts = vec![0i32; ns];
        for l in self.lines.iter() {
            counts[l.frontsector as usize] += 1;
            if l.backsector >= 0 && l.backsector != l.frontsector {
                counts[l.backsector as usize] += 1;
            }
        }
        let mut lb: Vec<i32> = Vec::new();
        for s in 0..ns {
            let mut bbox = [MININT, MAXINT, MAXINT, MININT]; // top bottom left right
            self.sectors[s].lines = lb.len();
            for (j, l) in self.lines.iter().enumerate() {
                if l.frontsector == s as i32 || l.backsector == s as i32 {
                    lb.push(j as i32);
                    for &vi in [l.v1, l.v2].iter() {
                        let (x, y) = self.vertexes[vi];
                        if x < bbox[BOXLEFT] {
                            bbox[BOXLEFT] = x;
                        } else if x > bbox[BOXRIGHT] {
                            bbox[BOXRIGHT] = x;
                        }
                        if y < bbox[BOXBOTTOM] {
                            bbox[BOXBOTTOM] = y;
                        } else if y > bbox[BOXTOP] {
                            bbox[BOXTOP] = y;
                        }
                    }
                }
            }
            let cnt = (lb.len() - self.sectors[s].lines) as i32;
            self.sectors[s].linecount = cnt;
            let _ = counts[s];
            if cnt == 0 {
                self.sectors[s].soundorg_x = 0;
                self.sectors[s].soundorg_y = 0;
            } else {
                self.sectors[s].soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
                self.sectors[s].soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            }
            let maxr = 32 * FRACUNIT;
            let mut block = bbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(maxr) >> 23;
            if block >= self.bmapheight {
                block = self.bmapheight - 1;
            }
            self.sectors[s].blockbox[BOXTOP] = block;
            block = bbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(maxr) >> 23;
            if block < 0 {
                block = 0;
            }
            self.sectors[s].blockbox[BOXBOTTOM] = block;
            block = bbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(maxr) >> 23;
            if block >= self.bmapwidth {
                block = self.bmapwidth - 1;
            }
            self.sectors[s].blockbox[BOXRIGHT] = block;
            block = bbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(maxr) >> 23;
            if block < 0 {
                block = 0;
            }
            self.sectors[s].blockbox[BOXLEFT] = block;
        }
        self.sectors[ns].lines = lb.len();
        self.linebuffer = lb;
    }

    fn load_things(&mut self, lump: usize) {
        let d = self.wad.lump(lump).to_vec();
        let n = d.len() / 10;
        for i in 0..n {
            let p = i * 10;
            let mt = MapThing {
                x: rd16(&d, p) as i16,
                y: rd16(&d, p + 2) as i16,
                angle: rd16(&d, p + 4) as i16,
                type_: rd16(&d, p + 6) as i16,
                options: rd16(&d, p + 8) as i16,
            };
            if self.gamemode != COMMERCIAL {
                match mt.type_ {
                    68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84 => break,
                    _ => {}
                }
            }
            self.spawn_map_thing(mt);
        }
    }

    pub fn spawn_map_thing(&mut self, mt: MapThing) {
        if mt.type_ == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(mt);
            }
            return;
        }
        if mt.type_ <= 0 {
            return;
        }
        if mt.type_ <= 4 {
            self.playerstarts[(mt.type_ - 1) as usize] = mt;
            self.playerstart_seen[(mt.type_ - 1) as usize] = true;
            if self.deathmatch == 0 {
                self.spawn_player(mt);
            }
            return;
        }
        if !self.netgame && (mt.options & 16) != 0 {
            return;
        }
        let bit: i32 = if self.gameskill == 0 {
            1
        } else if self.gameskill == 4 {
            4
        } else {
            1i32.wrapping_shl(((self.gameskill - 1) & 31) as u32)
        };
        if (mt.options as i32) & bit == 0 {
            return;
        }
        let mut i = NUMMOBJTYPES;
        for k in 0..NUMMOBJTYPES {
            if mt.type_ as i32 == self.mobjinfo[k].doomednum {
                i = k;
                break;
            }
        }
        if i == NUMMOBJTYPES {
            crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.type_, mt.x, mt.y));
        }
        if self.deathmatch != 0 && (self.mobjinfo[i].flags & MF_NOT_IN_DEATHMATCH) != 0 {
            return;
        }
        if self.nomonsters && (i as i32 == MT_LOST_SOUL || (self.mobjinfo[i].flags & MF_COUNTS_AS_KILL) != 0) {
            return;
        }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let z = if self.mobjinfo[i].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i as i32);
        let m = mo as usize;
        self.mobjs[m].spawnpoint = mt;
        if self.mobjs[m].tics > 0 {
            let r = self.rng.p();
            self.mobjs[m].tics = 1 + r % self.mobjs[m].tics;
        }
        if self.mobjs[m].flags & MF_COUNTS_AS_KILL != 0 {
            self.totalkills += 1;
        }
        if self.mobjs[m].flags & MF_COUNTS_AS_ITEM != 0 {
            self.totalitems += 1;
        }
        self.mobjs[m].angle = ANG45.wrapping_mul(((mt.angle as i32) / 45) as u32);
        if mt.options & 8 != 0 {
            self.mobjs[m].flags |= MF_AMBUSH;
        }
    }
}
