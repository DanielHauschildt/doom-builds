// Loading a level (chapter 03 §2, §3).
use crate::fixed::*;
use crate::game::*;
use crate::wad::*;

pub const MAPBLOCKSHIFT: i32 = 23;
pub const MAXRADIUS: i32 = 32 * FRACUNIT;

impl Game {
    pub fn map_lump_name(&self, episode: i32, map: i32) -> String {
        if self.is_commercial() {
            format!("MAP{:02}", map)
        } else {
            format!("E{}M{}", episode, map)
        }
    }

    pub fn flat_num_for_name(&self, name: &[u8]) -> i32 {
        let n = name_from_bytes(name);
        match self.wad.check_num8(&n) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", name_str(&n))),
        }
    }

    pub fn texture_num_for_name(&self, name: &[u8]) -> i32 {
        if !name.is_empty() && name[0] == b'-' {
            return 0;
        }
        let n = name_from_bytes(name);
        for (i, t) in self.texture_names.iter().enumerate() {
            if *t == n {
                return i as i32;
            }
        }
        crate::fatal(&format!("R_TextureNumForName: {} not found", name_str(&n)))
    }

    pub fn check_texture_num_for_name(&self, name: &str) -> Option<i32> {
        if name.starts_with('-') {
            return Some(0);
        }
        let n = name8(name);
        self.texture_names.iter().position(|t| *t == n).map(|i| i as i32)
    }

    /// P_SetupLevel
    pub fn setup_level(&mut self, episode: i32, map: i32) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for p in self.players.iter_mut() {
            p.killcount = 0;
            p.secretcount = 0;
            p.itemcount = 0;
        }
        let cp = self.consoleplayer;
        self.players[cp].viewz = 1;
        self.sound_start_level();
        // all objects and movers gone
        self.mobjs.clear();
        self.thinkers.clear();
        self.movers.clear();
        self.removed_thinkers = 0;
        for p in self.players.iter_mut() {
            p.mo = None;
            p.attacker = None;
        }
        let lumpname = self.map_lump_name(episode, map);
        let lumpnum = match self.wad.check_num(&lumpname) {
            Some(n) => n,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", lumpname)),
        };
        self.leveltime = 0;
        self.load_map(lumpnum);
        self.bodyqueslot = 0;
        self.bodyque.clear();
        self.dmatch_starts.clear();
        self.load_things(lumpnum + 1);
        if self.deathmatch == 0 {
            // chapter 04 §5.1: a player in the game without a start in the map is a fatal error
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] && self.players[i].mo.is_none() {
                    crate::fatal(&format!("P_SetupLevel: missing start for player {}", i));
                }
            }
        }
        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.deathmatch_spawn_player(i, true);
                }
            }
        }
        self.itemrespawnque.clear();
        self.spawn_specials();
    }

    fn load_map(&mut self, lumpnum: usize) {
        let mut lvl = Level::empty();
        // vertexes
        let d = self.wad.lump(lumpnum + 4);
        for i in 0..d.len() / 4 {
            lvl.vertexes.push(Vertex { x: rd_i16(d, i * 4) << FRACBITS, y: rd_i16(d, i * 4 + 2) << FRACBITS });
        }
        // sectors
        let d = self.wad.lump(lumpnum + 8).to_vec();
        for i in 0..d.len() / 26 {
            let o = i * 26;
            let s = Sector {
                floorheight: rd_i16(&d, o) << FRACBITS,
                ceilingheight: rd_i16(&d, o + 2) << FRACBITS,
                floorpic: self.flat_num_for_name(&d[o + 4..o + 12]),
                ceilingpic: self.flat_num_for_name(&d[o + 12..o + 20]),
                lightlevel: rd_i16(&d, o + 20),
                special: rd_i16(&d, o + 22),
                tag: rd_i16(&d, o + 24),
                ..Default::default()
            };
            lvl.sectors.push(s);
        }
        lvl.numsectors = lvl.sectors.len();
        // made-up sector for segs of two-sided lines without a back side
        lvl.sectors.push(Sector { floorheight: 1675863, ceilingheight: 7341812, ..Default::default() });
        // sides
        let d = self.wad.lump(lumpnum + 3).to_vec();
        for i in 0..d.len() / 30 {
            let o = i * 30;
            lvl.sides.push(Side {
                textureoffset: rd_i16(&d, o) << FRACBITS,
                rowoffset: rd_i16(&d, o + 2) << FRACBITS,
                toptexture: self.texture_num_for_name(&d[o + 4..o + 12]),
                bottomtexture: self.texture_num_for_name(&d[o + 12..o + 20]),
                midtexture: self.texture_num_for_name(&d[o + 20..o + 28]),
                sector: rd_i16(&d, o + 28) as usize,
            });
        }
        // lines
        let d = self.wad.lump(lumpnum + 2);
        for i in 0..d.len() / 14 {
            let o = i * 14;
            let v1i = rd_u16(d, o) as usize;
            let v2i = rd_u16(d, o + 2) as usize;
            let v1 = lvl.vertexes[v1i];
            let v2 = lvl.vertexes[v2i];
            let dx = v2.x.wrapping_sub(v1.x);
            let dy = v2.y.wrapping_sub(v1.y);
            let slopetype = if dx == 0 {
                SlopeType::Vertical
            } else if dy == 0 {
                SlopeType::Horizontal
            } else if fixed_div(dy, dx) > 0 {
                SlopeType::Positive
            } else {
                SlopeType::Negative
            };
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
            let s0 = rd_i16(d, o + 10);
            let s1 = rd_i16(d, o + 12);
            if s0 == -1 {
                crate::fatal(&format!("line {} has no front side", i));
            }
            let frontsector = lvl.sides[s0 as usize].sector;
            let backsector = if s1 != -1 { Some(lvl.sides[s1 as usize].sector) } else { None };
            lvl.lines.push(Line {
                v1,
                v2,
                v1i,
                v2i,
                dx,
                dy,
                flags: rd_i16(d, o + 4),
                special: rd_i16(d, o + 6),
                tag: rd_i16(d, o + 8),
                sidenum: [s0, s1],
                bbox,
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        // subsectors (raw)
        let d = self.wad.lump(lumpnum + 6);
        for i in 0..d.len() / 4 {
            lvl.subsectors.push(Subsector { sector: 0, numlines: rd_u16(d, i * 4) as usize, firstline: rd_u16(d, i * 4 + 2) as usize });
        }
        // nodes
        let d = self.wad.lump(lumpnum + 7);
        for i in 0..d.len() / 28 {
            let o = i * 28;
            let mut n = Node {
                x: rd_i16(d, o) << FRACBITS,
                y: rd_i16(d, o + 2) << FRACBITS,
                dx: rd_i16(d, o + 4) << FRACBITS,
                dy: rd_i16(d, o + 6) << FRACBITS,
                ..Default::default()
            };
            for j in 0..2 {
                for k in 0..4 {
                    n.bbox[j][k] = rd_i16(d, o + 8 + j * 8 + k * 2) << FRACBITS;
                }
                n.children[j] = rd_u16(d, o + 24 + j * 2) as u16;
            }
            lvl.nodes.push(n);
        }
        // segs
        let d = self.wad.lump(lumpnum + 5);
        for i in 0..d.len() / 12 {
            let o = i * 12;
            let v1 = lvl.vertexes[rd_u16(d, o) as usize];
            let v2 = lvl.vertexes[rd_u16(d, o + 2) as usize];
            let angle = (rd_i16(d, o + 4) as u32) << 16;
            let linedef = rd_u16(d, o + 6) as usize;
            let side = rd_i16(d, o + 8);
            let offset = rd_i16(d, o + 10) << FRACBITS;
            let ldef = lvl.lines[linedef];
            let sn = ldef.sidenum[(side & 1) as usize];
            if sn == -1 {
                crate::fatal(&format!("seg {} refers to a missing side", i));
            }
            let sidedef = sn as usize;
            let frontsector = lvl.sides[sidedef].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let o2 = ldef.sidenum[((side ^ 1) & 1) as usize];
                if o2 == -1 { Some(lvl.numsectors) } else { Some(lvl.sides[o2 as usize].sector) }
            } else {
                None
            };
            lvl.segs.push(Seg { v1, v2, offset, angle, sidedef, linedef, frontsector, backsector });
        }
        // blockmap
        let d = self.wad.lump(lumpnum + 10);
        for i in 0..d.len() / 2 {
            lvl.blockmap.push(rd_i16(d, i * 2) as i16);
        }
        if lvl.blockmap.len() < 4 {
            crate::fatal("blockmap too short");
        }
        lvl.bmaporgx = (lvl.blockmap[0] as i32) << FRACBITS;
        lvl.bmaporgy = (lvl.blockmap[1] as i32) << FRACBITS;
        lvl.bmapwidth = lvl.blockmap[2] as i32;
        lvl.bmapheight = lvl.blockmap[3] as i32;
        let nb = (lvl.bmapwidth.max(0) * lvl.bmapheight.max(0)) as usize;
        lvl.blocklinks = vec![None; nb];
        // group lines
        for i in 0..lvl.subsectors.len() {
            let seg = lvl.segs[lvl.subsectors[i].firstline];
            lvl.subsectors[i].sector = lvl.sides[seg.sidedef].sector;
        }
        let ns = lvl.numsectors;
        for s in 0..ns {
            let start = lvl.linebuffer.len();
            let mut bbox = [MININT, MAXINT, MAXINT, MININT]; // top bottom left right
            for (li, l) in lvl.lines.iter().enumerate() {
                if l.frontsector == s || l.backsector == Some(s) {
                    lvl.linebuffer.push(li);
                    for v in [l.v1, l.v2] {
                        if v.x < bbox[BOXLEFT] {
                            bbox[BOXLEFT] = v.x;
                        } else if v.x > bbox[BOXRIGHT] {
                            bbox[BOXRIGHT] = v.x;
                        }
                        if v.y < bbox[BOXBOTTOM] {
                            bbox[BOXBOTTOM] = v.y;
                        } else if v.y > bbox[BOXTOP] {
                            bbox[BOXTOP] = v.y;
                        }
                    }
                }
            }
            let sec = &mut lvl.sectors[s];
            sec.lines_start = start;
            sec.linecount = lvl.linebuffer.len() - start;
            if sec.linecount == 0 {
                sec.soundorg = (0, 0);
            } else {
                sec.soundorg = (bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2, bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2);
            }
            sec.bbox = bbox;
            let mut block = (bbox[BOXTOP].wrapping_sub(lvl.bmaporgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if block >= lvl.bmapheight {
                block = lvl.bmapheight - 1;
            }
            sec.blockbox[BOXTOP] = block;
            let mut block = (bbox[BOXBOTTOM].wrapping_sub(lvl.bmaporgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if block < 0 {
                block = 0;
            }
            sec.blockbox[BOXBOTTOM] = block;
            let mut block = (bbox[BOXRIGHT].wrapping_sub(lvl.bmaporgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if block >= lvl.bmapwidth {
                block = lvl.bmapwidth - 1;
            }
            sec.blockbox[BOXRIGHT] = block;
            let mut block = (bbox[BOXLEFT].wrapping_sub(lvl.bmaporgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if block < 0 {
                block = 0;
            }
            sec.blockbox[BOXLEFT] = block;
        }
        // reject, padded per chapter 03 §2.9 (see reject_byte)
        let d = self.wad.lump(lumpnum + 9);
        lvl.rejectlen = d.len();
        let n = lvl.linebuffer.len() as u32;
        let pad: [u32; 4] = [n.wrapping_mul(4).wrapping_add(24), 0, 50, 0x1D4A11];
        for (k, v) in pad.iter().enumerate() {
            lvl.reject_pad[k * 4..k * 4 + 4].copy_from_slice(&v.to_le_bytes());
        }
        let rej = d.to_vec();
        lvl.reject = rej;
        self.lvl = lvl;
    }

    fn load_things(&mut self, lumpnum: usize) {
        let d = self.wad.lump(lumpnum).to_vec();
        for i in 0..d.len() / 10 {
            let o = i * 10;
            let mt = MapThing {
                x: rd_i16(&d, o) as i16,
                y: rd_i16(&d, o + 2) as i16,
                angle: rd_i16(&d, o + 4) as i16,
                type_: rd_i16(&d, o + 6) as i16,
                options: rd_i16(&d, o + 8) as i16,
            };
            if !self.is_commercial() {
                if matches!(mt.type_, 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84) {
                    break;
                }
            }
            self.spawn_map_thing(mt);
        }
    }
}
