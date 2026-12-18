// P_SetupLevel and map loading
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::wad::*;

pub fn clear_box(b: &mut [Fixed; 4]) {
    b[BOXTOP] = i32::MIN;
    b[BOXRIGHT] = i32::MIN;
    b[BOXBOTTOM] = i32::MAX;
    b[BOXLEFT] = i32::MAX;
}
pub fn add_to_box(b: &mut [Fixed; 4], x: Fixed, y: Fixed) {
    if x < b[BOXLEFT] { b[BOXLEFT] = x; } else if x > b[BOXRIGHT] { b[BOXRIGHT] = x; }
    if y < b[BOXBOTTOM] { b[BOXBOTTOM] = y; } else if y > b[BOXTOP] { b[BOXTOP] = y; }
}

impl Game {
    pub fn map_lump_name(&self, episode: i32, map: i32) -> String {
        if self.commercial() { format!("MAP{:02}", map) } else { format!("E{}M{}", episode, map) }
    }

    pub fn p_setup_level(&mut self, episode: i32, map: i32, skill: i32) {
        let _ = skill;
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
        self.players[self.consoleplayer].viewz = 1;
        self.s_start();
        // P_InitThinkers
        self.thinkers.clear();
        self.mobjs.clear();
        self.activeplats = [None; MAXPLATS];
        self.activeceilings = [None; MAXCEILINGS];
        for p in self.players.iter_mut() { p.mo = None; p.attacker = None; }
        self.braintargets.clear();
        self.braintargeton = 0;

        let name = self.map_lump_name(episode, map);
        let lumpnum = self.wad.get_num(&name);
        self.leveltime = 0;
        let mut lv = Level::default();
        // blockmap
        {
            let b = self.wad.lump(lumpnum + 10);
            lv.blockmap = (0..b.len() / 2).map(|i| rd_u16(b, i * 2)).collect();
            lv.bmaporgx = (lv.blockmap[0] as i16 as i32) << FRACBITS;
            lv.bmaporgy = (lv.blockmap[1] as i16 as i32) << FRACBITS;
            lv.bmapwidth = lv.blockmap[2] as i16 as i32;
            lv.bmapheight = lv.blockmap[3] as i16 as i32;
            lv.blocklinks = vec![None; (lv.bmapwidth * lv.bmapheight) as usize];
        }
        // vertexes
        {
            let b = self.wad.lump(lumpnum + 4);
            for i in 0..b.len() / 4 {
                lv.vertexes.push(Vertex { x: (rd_i16(b, i * 4) as i32) << FRACBITS, y: (rd_i16(b, i * 4 + 2) as i32) << FRACBITS });
            }
        }
        // sectors
        {
            let b = self.wad.lump(lumpnum + 8);
            for i in 0..b.len() / 26 {
                let o = i * 26;
                lv.sectors.push(Sector {
                    floorheight: (rd_i16(b, o) as i32) << FRACBITS,
                    ceilingheight: (rd_i16(b, o + 2) as i32) << FRACBITS,
                    floorpic: self.rd.flat_num(&self.wad, &name8(&b[o + 4..o + 12])),
                    ceilingpic: self.rd.flat_num(&self.wad, &name8(&b[o + 12..o + 20])),
                    lightlevel: rd_i16(b, o + 20) as i32,
                    special: rd_i16(b, o + 22) as i32,
                    tag: rd_i16(b, o + 24) as i32,
                    ..Default::default()
                });
            }
        }
        // sidedefs
        {
            let b = self.wad.lump(lumpnum + 3);
            for i in 0..b.len() / 30 {
                let o = i * 30;
                lv.sides.push(Side {
                    textureoffset: (rd_i16(b, o) as i32) << FRACBITS,
                    rowoffset: (rd_i16(b, o + 2) as i32) << FRACBITS,
                    toptexture: self.rd.texture_num(&name8(&b[o + 4..o + 12])),
                    bottomtexture: self.rd.texture_num(&name8(&b[o + 12..o + 20])),
                    midtexture: self.rd.texture_num(&name8(&b[o + 20..o + 28])),
                    sector: rd_i16(b, o + 28) as u16 as usize,
                });
            }
        }
        // linedefs
        {
            let b = self.wad.lump(lumpnum + 2);
            for i in 0..b.len() / 14 {
                let o = i * 14;
                let v1 = lv.vertexes[rd_u16(b, o) as usize];
                let v2 = lv.vertexes[rd_u16(b, o + 2) as usize];
                let dx = v2.x - v1.x;
                let dy = v2.y - v1.y;
                let slopetype = if dx == 0 {
                    SlopeType::Vertical
                } else if dy == 0 {
                    SlopeType::Horizontal
                } else if crate::tables::fixed_div(dy, dx) > 0 {
                    SlopeType::Positive
                } else {
                    SlopeType::Negative
                };
                let mut bbox = [0; 4];
                if v1.x < v2.x { bbox[BOXLEFT] = v1.x; bbox[BOXRIGHT] = v2.x; } else { bbox[BOXLEFT] = v2.x; bbox[BOXRIGHT] = v1.x; }
                if v1.y < v2.y { bbox[BOXBOTTOM] = v1.y; bbox[BOXTOP] = v2.y; } else { bbox[BOXBOTTOM] = v2.y; bbox[BOXTOP] = v1.y; }
                let s0 = rd_i16(b, o + 10) as i32;
                let s1 = rd_i16(b, o + 12) as i32;
                let frontsector = if s0 != -1 { lv.sides[s0 as usize].sector } else { 0 };
                let backsector = if s1 != -1 { Some(lv.sides[s1 as usize].sector) } else { None };
                lv.lines.push(Line {
                    v1, v2, dx, dy,
                    flags: rd_i16(b, o + 4) as i32,
                    special: rd_i16(b, o + 6) as i32,
                    tag: rd_i16(b, o + 8) as i32,
                    sidenum: [s0, s1],
                    bbox, slopetype, frontsector, backsector,
                    validcount: 0, specialdata: None,
                });
            }
        }
        // subsectors
        {
            let b = self.wad.lump(lumpnum + 6);
            for i in 0..b.len() / 4 {
                lv.subsectors.push(Subsector { sector: 0, numlines: rd_u16(b, i * 4) as usize, firstline: rd_u16(b, i * 4 + 2) as usize });
            }
        }
        // nodes
        {
            let b = self.wad.lump(lumpnum + 7);
            for i in 0..b.len() / 28 {
                let o = i * 28;
                let mut n = Node {
                    x: (rd_i16(b, o) as i32) << FRACBITS,
                    y: (rd_i16(b, o + 2) as i32) << FRACBITS,
                    dx: (rd_i16(b, o + 4) as i32) << FRACBITS,
                    dy: (rd_i16(b, o + 6) as i32) << FRACBITS,
                    bbox: [[0; 4]; 2],
                    children: [rd_u16(b, o + 24), rd_u16(b, o + 26)],
                };
                for j in 0..2 {
                    for k in 0..4 {
                        n.bbox[j][k] = (rd_i16(b, o + 8 + j * 8 + k * 2) as i32) << FRACBITS;
                    }
                }
                lv.nodes.push(n);
            }
        }
        // segs
        {
            let b = self.wad.lump(lumpnum + 5);
            for i in 0..b.len() / 12 {
                let o = i * 12;
                let linedef = rd_u16(b, o + 6) as usize;
                let side = rd_i16(b, o + 8) as usize;
                let ldef = lv.lines[linedef];
                let sidedef = ldef.sidenum[side] as usize;
                let frontsector = lv.sides[sidedef].sector;
                let backsector = if ldef.flags & ML_TWOSIDED != 0 && ldef.sidenum[side ^ 1] != -1 {
                    Some(lv.sides[ldef.sidenum[side ^ 1] as usize].sector)
                } else {
                    None
                };
                lv.segs.push(Seg {
                    v1: lv.vertexes[rd_u16(b, o) as usize],
                    v2: lv.vertexes[rd_u16(b, o + 2) as usize],
                    angle: ((rd_i16(b, o + 4) as i32) << 16) as u32,
                    offset: (rd_i16(b, o + 10) as i32) << 16,
                    linedef, sidedef, frontsector, backsector,
                });
            }
        }
        lv.reject = self.wad.lump(lumpnum + 9).to_vec();
        // group lines
        for ss in lv.subsectors.iter_mut() {
            ss.sector = lv.sides[lv.segs[ss.firstline].sidedef].sector;
        }
        for (li, l) in lv.lines.iter().enumerate() {
            lv.sectors[l.frontsector].lines.push(li);
            if let Some(bs) = l.backsector {
                if bs != l.frontsector {
                    lv.sectors[bs].lines.push(li);
                }
            }
        }
        for s in lv.sectors.iter_mut() {
            s.lines.sort();
            let mut bbox = [0; 4];
            clear_box(&mut bbox);
            for &li in &s.lines {
                let l = &lv.lines[li];
                add_to_box(&mut bbox, l.v1.x, l.v1.y);
                add_to_box(&mut bbox, l.v2.x, l.v2.y);
            }
            s.soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
            s.soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            let mut block = (bbox[BOXTOP].wrapping_sub(lv.bmaporgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            block = if block >= lv.bmapheight { lv.bmapheight - 1 } else { block };
            s.blockbox[BOXTOP] = block;
            block = (bbox[BOXBOTTOM].wrapping_sub(lv.bmaporgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            block = if block < 0 { 0 } else { block };
            s.blockbox[BOXBOTTOM] = block;
            block = (bbox[BOXRIGHT].wrapping_sub(lv.bmaporgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            block = if block >= lv.bmapwidth { lv.bmapwidth - 1 } else { block };
            s.blockbox[BOXRIGHT] = block;
            block = (bbox[BOXLEFT].wrapping_sub(lv.bmaporgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            block = if block < 0 { 0 } else { block };
            s.blockbox[BOXLEFT] = block;
        }
        // things
        {
            let b = self.wad.lump(lumpnum + 1);
            for i in 0..b.len() / 10 {
                let o = i * 10;
                lv.mapthings.push(MapThing {
                    x: rd_i16(b, o), y: rd_i16(b, o + 2), angle: rd_i16(b, o + 4), type_: rd_i16(b, o + 6), options: rd_i16(b, o + 8),
                });
            }
        }
        self.lv = lv;
        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        let things = self.lv.mapthings.clone();
        for mt in things.iter() {
            if !self.commercial() {
                match mt.type_ {
                    68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84 => break,
                    _ => {}
                }
            }
            self.p_spawn_map_thing(mt);
        }
        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.g_deathmatch_spawn_player(i);
                }
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.p_spawn_specials();
    }

    pub fn p_spawn_map_thing(&mut self, mt: &MapThing) {
        if mt.type_ == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(*mt);
            }
            return;
        }
        if mt.type_ <= 0 {
            return;
        }
        if mt.type_ <= 4 {
            self.playerstarts[(mt.type_ - 1) as usize] = *mt;
            if self.deathmatch == 0 {
                self.p_spawn_player(mt);
            }
            return;
        }
        if !self.netgame && (mt.options & 16) != 0 {
            return;
        }
        let bit = if self.gameskill == 0 { 1 } else if self.gameskill == 4 { 4 } else { 1 << (self.gameskill - 1) };
        if (mt.options as i32 & bit) == 0 {
            return;
        }
        let Some(i) = self.mobjinfo.iter().position(|m| m.doomednum == mt.type_ as i32) else {
            eprintln!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.type_, mt.x, mt.y);
            return;
        };
        if self.deathmatch != 0 && self.mobjinfo[i].flags & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == MT_SKULL || self.mobjinfo[i].flags & MF_COUNTKILL != 0) {
            return;
        }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.p_spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = *mt;
        if self.mobjs[mo].tics > 0 {
            let t = self.mobjs[mo].tics;
            self.mobjs[mo].tics = 1 + (self.p_random() % t);
        }
        if self.mobjs[mo].flags & MF_COUNTKILL != 0 { self.totalkills += 1; }
        if self.mobjs[mo].flags & MF_COUNTITEM != 0 { self.totalitems += 1; }
        self.mobjs[mo].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        if mt.options & 8 != 0 {
            // MTF_AMBUSH
            self.mobjs[mo].flags |= MF_AMBUSH;
        }
    }

    pub fn p_spawn_player(&mut self, mt: &MapThing) {
        let pn = (mt.type_ - 1) as usize;
        if !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PlayerState::Reborn {
            self.g_player_reborn(pn);
        }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let mo = self.p_spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        if mt.type_ > 1 {
            self.mobjs[mo].flags |= ((mt.type_ - 1) as u32) << MF_TRANSSHIFT;
        }
        self.mobjs[mo].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.mobjs[mo].player = Some(pn);
        self.mobjs[mo].health = self.players[pn].health;
        let p = &mut self.players[pn];
        p.mo = Some(mo);
        p.playerstate = PlayerState::Live;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.p_setup_psprites(pn);
        if self.deathmatch != 0 {
            self.players[pn].cards = [true; NUMCARDS];
        }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }
}
