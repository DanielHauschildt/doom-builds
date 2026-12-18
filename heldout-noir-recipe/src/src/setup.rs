// Loading a level (chapter 03 §2, §3).
use crate::defs::*;
use crate::game::Game;
use crate::math::*;
use crate::wad::*;

impl Game {
    pub fn setup_level(&mut self, episode: i32, map: i32) {
        // 1. totals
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
        // 2. mark
        self.players[self.consoleplayer].viewz = 1;
        // 3. sounds
        self.s_start();
        // 4. clear objects and movers
        self.mobjs.clear();
        self.thinkers.clear();
        self.movers.clear();
        // 5. find the map
        let lumpname = if self.is_commercial() { format!("MAP{:02}", map) } else { format!("E{}M{}", episode, map) };
        let lumpnum = match self.wad.check(&lumpname) {
            Some(l) => l,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", lumpname)),
        };
        self.leveltime = 0;
        // 6. load
        self.load_map(lumpnum);
        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        // 7. things
        self.load_things(lumpnum + 1);
        // 8. deathmatch starts
        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.deathmatch_spawn_player(i, true);
                }
            }
        }
        // 9. item queue
        self.iquehead = 0;
        self.iquetail = 0;
        // 10. specials
        self.spawn_specials();
    }

    fn load_map(&mut self, lumpnum: usize) {
        let mut lv = Level::default();
        // blockmap
        {
            let d = self.wad.data(lumpnum + 10);
            lv.blockmap = (0..d.len() / 2).map(|i| rd16(d, i * 2)).collect();
            if lv.blockmap.len() < 4 {
                crate::fatal("P_LoadBlockMap: blockmap too short");
            }
            lv.bmaporgx = (lv.blockmap[0] as i32) << FRACBITS;
            lv.bmaporgy = (lv.blockmap[1] as i32) << FRACBITS;
            lv.bmapwidth = lv.blockmap[2] as i32;
            lv.bmapheight = lv.blockmap[3] as i32;
            lv.blocklinks = vec![-1; (lv.bmapwidth.max(0) * lv.bmapheight.max(0)) as usize];
        }
        // vertexes
        {
            let d = self.wad.data(lumpnum + 4);
            for i in 0..d.len() / 4 {
                lv.vertexes.push(Vertex { x: (rd16(d, i * 4) as i32) << 16, y: (rd16(d, i * 4 + 2) as i32) << 16 });
            }
        }
        // sectors
        {
            let d = self.wad.data(lumpnum + 8).to_vec();
            for i in 0..d.len() / 26 {
                let o = i * 26;
                let s = Sector {
                    floorheight: (rd16(&d, o) as i32) << 16,
                    ceilingheight: (rd16(&d, o + 2) as i32) << 16,
                    floorpic: self.gfx.flat_num8(&self.wad, &d[o + 4..o + 12]),
                    ceilingpic: self.gfx.flat_num8(&self.wad, &d[o + 12..o + 20]),
                    lightlevel: rd16(&d, o + 20) as i32,
                    special: rd16(&d, o + 22) as i32,
                    tag: rd16(&d, o + 24) as i32,
                    thinglist: -1,
                    ..Default::default()
                };
                lv.sectors.push(s);
            }
            lv.numsectors = lv.sectors.len();
            // the made-up sector for two-sided segs without a back side
            lv.sectors.push(Sector { floorheight: 1675863, ceilingheight: 7341812, thinglist: -1, ..Default::default() });
        }
        // sides
        {
            let d = self.wad.data(lumpnum + 3).to_vec();
            for i in 0..d.len() / 30 {
                let o = i * 30;
                let sec = rd16(&d, o + 28) as u16 as usize;
                lv.sides.push(Side {
                    textureoffset: (rd16(&d, o) as i32) << 16,
                    rowoffset: (rd16(&d, o + 2) as i32) << 16,
                    toptexture: self.gfx.texture_num(&d[o + 4..o + 12]),
                    bottomtexture: self.gfx.texture_num(&d[o + 12..o + 20]),
                    midtexture: self.gfx.texture_num(&d[o + 20..o + 28]),
                    sector: sec.min(lv.numsectors.saturating_sub(1)),
                });
            }
        }
        // lines
        {
            let d = self.wad.data(lumpnum + 2);
            for i in 0..d.len() / 14 {
                let o = i * 14;
                let v1 = rd16(d, o) as u16 as usize;
                let v2 = rd16(d, o + 2) as u16 as usize;
                let p1 = lv.vertexes[v1];
                let p2 = lv.vertexes[v2];
                let dx = p2.x.wrapping_sub(p1.x);
                let dy = p2.y.wrapping_sub(p1.y);
                let slopetype = if dx == 0 {
                    SlopeType::Vertical
                } else if dy == 0 {
                    SlopeType::Horizontal
                } else if fixed_div(dy, dx) > 0 {
                    SlopeType::Positive
                } else {
                    SlopeType::Negative
                };
                let s0 = rd16(d, o + 10) as i32;
                let s1 = rd16(d, o + 12) as i32;
                if s0 == -1 {
                    crate::fatal("P_LoadLineDefs: line without a front side");
                }
                let frontsector = lv.sides[s0 as usize].sector;
                let backsector = if s1 != -1 { Some(lv.sides[s1 as usize].sector) } else { None };
                let bbox = [p1.y.max(p2.y), p1.y.min(p2.y), p1.x.min(p2.x), p1.x.max(p2.x)];
                lv.lines.push(Line {
                    v1, v2, dx, dy,
                    flags: rd16(d, o + 4) as i32,
                    special: rd16(d, o + 6) as i32,
                    tag: rd16(d, o + 8) as i32,
                    sidenum: [s0, s1],
                    bbox, slopetype, frontsector, backsector, validcount: 0,
                });
            }
        }
        // subsectors
        {
            let d = self.wad.data(lumpnum + 6);
            for i in 0..d.len() / 4 {
                lv.subsectors.push(Subsector { sector: 0, numlines: rd16(d, i * 4) as u16 as usize, firstline: rd16(d, i * 4 + 2) as u16 as usize });
            }
        }
        // nodes
        {
            let d = self.wad.data(lumpnum + 7);
            for i in 0..d.len() / 28 {
                let o = i * 28;
                let mut n = Node {
                    x: (rd16(d, o) as i32) << 16,
                    y: (rd16(d, o + 2) as i32) << 16,
                    dx: (rd16(d, o + 4) as i32) << 16,
                    dy: (rd16(d, o + 6) as i32) << 16,
                    ..Default::default()
                };
                for j in 0..2 {
                    for k in 0..4 {
                        n.bbox[j][k] = (rd16(d, o + 8 + j * 8 + k * 2) as i32) << 16;
                    }
                    n.children[j] = rdu16(d, o + 24 + j * 2);
                }
                lv.nodes.push(n);
            }
        }
        // segs
        {
            let d = self.wad.data(lumpnum + 5);
            for i in 0..d.len() / 12 {
                let o = i * 12;
                let linedef = rd16(d, o + 6) as u16 as usize;
                let side = rd16(d, o + 8) as i32;
                let ldef = lv.lines[linedef];
                let sn = ldef.sidenum[(side & 1) as usize];
                if sn == -1 {
                    crate::fatal("P_LoadSegs: seg on a missing side");
                }
                let frontsector = lv.sides[sn as usize].sector;
                let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                    let other = ldef.sidenum[((side ^ 1) & 1) as usize];
                    if other == -1 { Some(lv.numsectors) } else { Some(lv.sides[other as usize].sector) }
                } else {
                    None
                };
                lv.segs.push(Seg {
                    v1: rd16(d, o) as u16 as usize,
                    v2: rd16(d, o + 2) as u16 as usize,
                    angle: ((rd16(d, o + 4) as i32) << 16) as u32,
                    linedef,
                    offset: (rd16(d, o + 10) as i32) << 16,
                    sidedef: sn as usize,
                    frontsector,
                    backsector,
                });
            }
        }
        // group lines
        for ss in lv.subsectors.iter_mut() {
            let seg = &lv.segs[ss.firstline];
            ss.sector = lv.sides[seg.sidedef].sector;
        }
        let mut total = 0usize;
        for s in 0..lv.numsectors {
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN]; // top bottom left right
            lv.sectors[s].lines_start = lv.sector_lines.len();
            for (li, l) in lv.lines.iter().enumerate() {
                if l.frontsector == s || l.backsector == Some(s) {
                    lv.sector_lines.push(li);
                    for v in [l.v1, l.v2] {
                        let p = lv.vertexes[v];
                        if p.x < bbox[BOXLEFT] {
                            bbox[BOXLEFT] = p.x;
                        } else if p.x > bbox[BOXRIGHT] {
                            bbox[BOXRIGHT] = p.x;
                        }
                        if p.y < bbox[BOXBOTTOM] {
                            bbox[BOXBOTTOM] = p.y;
                        } else if p.y > bbox[BOXTOP] {
                            bbox[BOXTOP] = p.y;
                        }
                    }
                }
            }
            let cnt = lv.sector_lines.len() - lv.sectors[s].lines_start;
            total += cnt;
            let sec = &mut lv.sectors[s];
            sec.linecount = cnt;
            sec.soundorg = (bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2, bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2);
            let mut block = bbox[BOXTOP].wrapping_sub(lv.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
            if block >= lv.bmapheight {
                block = lv.bmapheight - 1;
            }
            sec.blockbox[BOXTOP] = block;
            block = bbox[BOXBOTTOM].wrapping_sub(lv.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
            if block < 0 {
                block = 0;
            }
            sec.blockbox[BOXBOTTOM] = block;
            block = bbox[BOXRIGHT].wrapping_sub(lv.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
            if block >= lv.bmapwidth {
                block = lv.bmapwidth - 1;
            }
            sec.blockbox[BOXRIGHT] = block;
            block = bbox[BOXLEFT].wrapping_sub(lv.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
            if block < 0 {
                block = 0;
            }
            sec.blockbox[BOXLEFT] = block;
        }
        // reject
        {
            let d = self.wad.data(lumpnum + 9);
            let need = (lv.numsectors * lv.numsectors + 7) / 8;
            let mut r = d.to_vec();
            if r.len() < need {
                let mut pad = Vec::new();
                pad.extend_from_slice(&((4 * total + 24) as u32).to_le_bytes());
                pad.extend_from_slice(&0u32.to_le_bytes());
                pad.extend_from_slice(&50u32.to_le_bytes());
                pad.extend_from_slice(&0x1D4A11u32.to_le_bytes());
                let mut k = 0;
                while r.len() < need {
                    r.push(if k < pad.len() { pad[k] } else { 0 });
                    k += 1;
                }
            }
            lv.reject = r;
        }
        self.level = lv;
    }

    fn load_things(&mut self, lump: usize) {
        let d = self.wad.data(lump).to_vec();
        let mut things = Vec::new();
        for i in 0..d.len() / 10 {
            let o = i * 10;
            things.push(MapThing { x: rd16(&d, o), y: rd16(&d, o + 2), angle: rd16(&d, o + 4), type_: rd16(&d, o + 6), options: rd16(&d, o + 8) });
        }
        self.level.things = things.clone();
        let mut start_seen = [false; 4];
        for mt in things {
            if !self.is_commercial() {
                match mt.type_ {
                    68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84 => break,
                    _ => {}
                }
            }
            if (1..=4).contains(&mt.type_) {
                start_seen[(mt.type_ - 1) as usize] = true;
            }
            self.spawn_map_thing(&mt);
        }
        if self.deathmatch == 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] && !start_seen[i] {
                    crate::fatal(&format!("P_LoadThings: Player {} start missing", i + 1));
                }
            }
        }
    }
}
