// Level setup (spec ch. 03 §2-4, ch. 04 spawning)
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::wad::*;

impl Game {
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() { return 0; }
        let mut nodenum = self.nodes.len() - 1;
        loop {
            let node = &self.nodes[nodenum];
            let side = point_on_node_side(x, y, node);
            let child = node.children[side];
            if child & 0x8000 != 0 { return (child & 0x7fff) as usize; }
            nodenum = child as usize;
        }
    }

    pub fn setup_level(&mut self, episode: i32, map: i32) {
        self.totalkills = 0; self.totalitems = 0; self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for p in self.players.iter_mut() { p.killcount = 0; p.secretcount = 0; p.itemcount = 0; }
        self.players[self.consoleplayer].viewz = 1;
        self.s_start();
        // free level memory
        self.mobjs.clear();
        for p in self.players.iter_mut() { p.attacker = None; }
        self.init_thinkers();

        let lumpname = if self.gamemode == GameMode::Commercial {
            format!("MAP{:02}", map)
        } else {
            format!("E{}M{}", (b'0' + episode as u8) as char, (b'0' + map as u8) as char)
        };
        let lumpnum = self.wad.get_num(&lumpname);
        self.leveltime = 0;

        self.load_blockmap(lumpnum + 10);
        self.load_vertexes(lumpnum + 4);
        self.load_sectors(lumpnum + 8);
        self.load_sidedefs(lumpnum + 3);
        self.load_linedefs(lumpnum + 2);
        self.load_subsectors(lumpnum + 6);
        self.load_nodes(lumpnum + 7);
        self.load_segs(lumpnum + 5);
        self.rejectmatrix = self.wad.lump(lumpnum + 9).to_vec();
        self.group_lines();

        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        self.load_things(lumpnum + 1);

        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.deathmatch_spawn_player(i);
                }
            }
        }
        self.iquehead = 0; self.iquetail = 0;
        self.spawn_specials();
        self.r_level_init();
    }

    fn load_blockmap(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        let n = d.len() / 2;
        let mut bm = Vec::with_capacity(n);
        for i in 0..n { bm.push(rd_i16(d, i * 2)); }
        self.bmaporgx = (bm[0] as i32) << FRACBITS;
        self.bmaporgy = (bm[1] as i32) << FRACBITS;
        self.bmapwidth = bm[2] as i32;
        self.bmapheight = bm[3] as i32;
        self.blockmaplump = bm;
        self.blocklinks = vec![None; (self.bmapwidth * self.bmapheight) as usize];
    }

    fn load_vertexes(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        self.vertexes = (0..d.len() / 4).map(|i| ((rd_i16(d, i * 4) as i32) << 16, (rd_i16(d, i * 4 + 2) as i32) << 16)).collect();
    }

    fn load_sectors(&mut self, lump: usize) {
        let d = self.wad.lump(lump).to_vec();
        self.sectors.clear();
        for i in 0..d.len() / 26 {
            let o = i * 26;
            let mut s = Sector::default();
            s.floorheight = (rd_i16(&d, o) as i32) << 16;
            s.ceilingheight = (rd_i16(&d, o + 2) as i32) << 16;
            s.floorpic = self.gfx.flat_num(&self.wad, &name8(&d[o + 4..o + 12])) as i16 as i32;
            s.ceilingpic = self.gfx.flat_num(&self.wad, &name8(&d[o + 12..o + 20])) as i16 as i32;
            s.lightlevel = rd_i16(&d, o + 20) as i32;
            s.special = rd_i16(&d, o + 22) as i32;
            s.tag = rd_i16(&d, o + 24) as i32;
            self.sectors.push(s);
        }
    }

    fn load_sidedefs(&mut self, lump: usize) {
        let d = self.wad.lump(lump).to_vec();
        self.sides.clear();
        for i in 0..d.len() / 30 {
            let o = i * 30;
            self.sides.push(Side {
                textureoffset: (rd_i16(&d, o) as i32) << 16,
                rowoffset: (rd_i16(&d, o + 2) as i32) << 16,
                toptexture: self.gfx.texture_num(&name8(&d[o + 4..o + 12])),
                bottomtexture: self.gfx.texture_num(&name8(&d[o + 12..o + 20])),
                midtexture: self.gfx.texture_num(&name8(&d[o + 20..o + 28])),
                sector: rd_i16(&d, o + 28) as usize,
            });
        }
    }

    fn load_linedefs(&mut self, lump: usize) {
        let d = self.wad.lump(lump).to_vec();
        self.lines.clear();
        for i in 0..d.len() / 14 {
            let o = i * 14;
            let mut l = Line::default();
            l.v1 = rd_i16(&d, o) as u16 as usize;
            l.v2 = rd_i16(&d, o + 2) as u16 as usize;
            l.flags = rd_i16(&d, o + 4) as i32;
            l.special = rd_i16(&d, o + 6) as i32;
            l.tag = rd_i16(&d, o + 8) as i32;
            l.sidenum = [rd_i16(&d, o + 10) as i32, rd_i16(&d, o + 12) as i32];
            let (x1, y1) = self.vertexes[l.v1];
            let (x2, y2) = self.vertexes[l.v2];
            l.dx = x2.wrapping_sub(x1);
            l.dy = y2.wrapping_sub(y1);
            l.slopetype = if l.dx == 0 { ST_VERTICAL } else if l.dy == 0 { ST_HORIZONTAL }
                else if fixed_div(l.dy, l.dx) > 0 { ST_POSITIVE } else { ST_NEGATIVE };
            if x1 < x2 { l.bbox[BOXLEFT] = x1; l.bbox[BOXRIGHT] = x2; } else { l.bbox[BOXLEFT] = x2; l.bbox[BOXRIGHT] = x1; }
            if y1 < y2 { l.bbox[BOXBOTTOM] = y1; l.bbox[BOXTOP] = y2; } else { l.bbox[BOXBOTTOM] = y2; l.bbox[BOXTOP] = y1; }
            l.frontsector = if l.sidenum[0] != -1 { Some(self.sides[l.sidenum[0] as usize].sector) } else { None };
            l.backsector = if l.sidenum[1] != -1 { Some(self.sides[l.sidenum[1] as usize].sector) } else { None };
            self.lines.push(l);
        }
    }

    fn load_subsectors(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        self.subsectors = (0..d.len() / 4).map(|i| Subsector { sector: 0, numlines: rd_i16(d, i * 4) as u16 as usize, firstline: rd_i16(d, i * 4 + 2) as u16 as usize }).collect();
    }

    fn load_nodes(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        let mut v = Vec::new();
        for i in 0..d.len() / 28 {
            let o = i * 28;
            let mut n = Node::default();
            n.x = (rd_i16(d, o) as i32) << 16;
            n.y = (rd_i16(d, o + 2) as i32) << 16;
            n.dx = (rd_i16(d, o + 4) as i32) << 16;
            n.dy = (rd_i16(d, o + 6) as i32) << 16;
            for j in 0..2 { for k in 0..4 { n.bbox[j][k] = (rd_i16(d, o + 8 + j * 8 + k * 2) as i32) << 16; } }
            n.children = [rd_u16(d, o + 24), rd_u16(d, o + 26)];
            v.push(n);
        }
        self.nodes = v;
    }

    fn load_segs(&mut self, lump: usize) {
        let d = self.wad.lump(lump).to_vec();
        self.segs.clear();
        for i in 0..d.len() / 12 {
            let o = i * 12;
            let linedef = rd_i16(&d, o + 6) as u16 as usize;
            let side = rd_i16(&d, o + 8) as usize;
            let ld = &self.lines[linedef];
            let sidedef = ld.sidenum[side] as usize;
            let frontsector = self.sides[sidedef].sector;
            let backsector = if ld.flags & ML_TWOSIDED != 0 {
                let sn = ld.sidenum[side ^ 1];
                if sn >= 0 { Some(self.sides[sn as usize].sector) } else { None }
            } else { None };
            self.segs.push(Seg {
                v1: rd_i16(&d, o) as u16 as usize,
                v2: rd_i16(&d, o + 2) as u16 as usize,
                angle: ((rd_i16(&d, o + 4) as u16 as u32) << 16),
                linedef, offset: (rd_i16(&d, o + 10) as i32) << 16,
                sidedef, frontsector, backsector,
            });
        }
    }

    fn group_lines(&mut self) {
        for i in 0..self.subsectors.len() {
            let seg = &self.segs[self.subsectors[i].firstline];
            self.subsectors[i].sector = self.sides[seg.sidedef].sector;
        }
        for s in self.sectors.iter_mut() { s.linecount = 0; }
        for li in 0..self.lines.len() {
            let f = self.lines[li].frontsector.unwrap();
            self.sectors[f].linecount += 1;
            if let Some(b) = self.lines[li].backsector {
                if b != f { self.sectors[b].linecount += 1; }
            }
        }
        self.linebuffer.clear();
        for si in 0..self.sectors.len() {
            let mut bbox = [0; 4];
            clear_box(&mut bbox);
            self.sectors[si].lines_start = self.linebuffer.len();
            let mut count = 0;
            for li in 0..self.lines.len() {
                let l = &self.lines[li];
                if l.frontsector == Some(si) || l.backsector == Some(si) {
                    self.linebuffer.push(li);
                    count += 1;
                    let (x1, y1) = self.vertexes[l.v1];
                    let (x2, y2) = self.vertexes[l.v2];
                    add_to_box(&mut bbox, x1, y1);
                    add_to_box(&mut bbox, x2, y2);
                }
            }
            if count != self.sectors[si].linecount { crate::fatal("P_GroupLines: miscounted"); }
            let s = &mut self.sectors[si];
            s.soundorg = (bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2, bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2);
            let b = (bbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            s.blockbox[BOXTOP] = if b >= self.bmapheight { self.bmapheight - 1 } else { b };
            let b = (bbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            s.blockbox[BOXBOTTOM] = if b < 0 { 0 } else { b };
            let b = (bbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            s.blockbox[BOXRIGHT] = if b >= self.bmapwidth { self.bmapwidth - 1 } else { b };
            let b = (bbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            s.blockbox[BOXLEFT] = if b < 0 { 0 } else { b };
        }
    }

    fn load_things(&mut self, lump: usize) {
        let d = self.wad.lump(lump).to_vec();
        for i in 0..d.len() / 10 {
            let o = i * 10;
            let mt = MapThing { x: rd_i16(&d, o), y: rd_i16(&d, o + 2), angle: rd_i16(&d, o + 4), type_: rd_i16(&d, o + 6), options: rd_i16(&d, o + 8) };
            if self.gamemode != GameMode::Commercial && matches!(mt.type_, 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84) {
                break;
            }
            self.spawn_map_thing(mt);
        }
    }

    pub fn spawn_map_thing(&mut self, mt: MapThing) {
        if mt.type_ == 11 {
            if self.deathmatchstarts.len() < 10 { self.deathmatchstarts.push(mt); }
            return;
        }
        if mt.type_ <= 4 {
            if mt.type_ <= 0 { return; } // undefined in original
            self.playerstarts[(mt.type_ - 1) as usize] = mt;
            if self.deathmatch == 0 { self.spawn_player(mt); }
            return;
        }
        if !self.netgame && (mt.options & 16) != 0 { return; }
        let bit = if self.gameskill == SK_BABY { 1 } else if self.gameskill == SK_NIGHTMARE { 4 } else { 1 << (self.gameskill - 1) };
        if (mt.options as i32 & bit) == 0 { return; }
        let i = match self.mobjinfo.iter().position(|m| m.doomednum == mt.type_ as i32) {
            Some(i) => i,
            None => { crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.type_, mt.x, mt.y)); }
        };
        if self.deathmatch != 0 && (self.mobjinfo[i].flags & MF_NOTDMATCH) != 0 { return; }
        if self.nomonsters && (i as i32 == MT_SKULL || (self.mobjinfo[i].flags & MF_COUNTKILL) != 0) { return; }
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let m = self.spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, z, i as i32);
        self.mobjs[m].spawnpoint = mt;
        if self.mobjs[m].tics > 0 {
            let r = self.p_random();
            self.mobjs[m].tics = 1 + r % self.mobjs[m].tics;
        }
        if self.mobjs[m].flags & MF_COUNTKILL != 0 { self.totalkills += 1; }
        if self.mobjs[m].flags & MF_COUNTITEM != 0 { self.totalitems += 1; }
        self.mobjs[m].angle = snap_angle(mt.angle);
        if mt.options & 8 != 0 { self.mobjs[m].flags |= MF_AMBUSH; }
    }

    pub fn spawn_player(&mut self, mt: MapThing) {
        let pn = (mt.type_ - 1) as usize;
        if !self.playeringame[pn] { return; }
        if self.players[pn].playerstate == PST_REBORN { self.player_reborn(pn); }
        let m = self.spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, ONFLOORZ, MT_PLAYER);
        if mt.type_ > 1 { self.mobjs[m].flags |= ((mt.type_ - 1) as i32) << MF_TRANSSHIFT; }
        self.mobjs[m].angle = snap_angle(mt.angle);
        self.mobjs[m].player = Some(pn);
        self.mobjs[m].health = self.players[pn].health;
        let p = &mut self.players[pn];
        p.mo = Some(m);
        p.playerstate = PST_LIVE;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0; p.bonuscount = 0; p.extralight = 0; p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.setup_psprites(pn);
        if self.deathmatch != 0 { for c in 0..NUMCARDS { self.players[pn].cards[c] = true; } }
        if pn == self.consoleplayer { self.st_start(); self.hu_start(); }
    }

    pub fn player_reborn(&mut self, pn: usize) {
        let p = &self.players[pn];
        let frags = p.frags; let k = p.killcount; let it = p.itemcount; let s = p.secretcount;
        self.players[pn] = Player::default();
        let p = &mut self.players[pn];
        p.frags = frags; p.killcount = k; p.itemcount = it; p.secretcount = s;
        p.usedown = true; p.attackdown = true;
        p.playerstate = PST_LIVE;
        p.health = MAXHEALTH;
        p.readyweapon = WP_PISTOL; p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST as usize] = true;
        p.weaponowned[WP_PISTOL as usize] = true;
        p.ammo[AM_CLIP as usize] = 50;
        p.maxammo = MAXAMMO;
    }

    pub fn check_spot(&mut self, pn: usize, mt: MapThing) -> bool {
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        if self.players[pn].mo.is_none() {
            for i in 0..pn {
                if let Some(m) = self.players[i].mo {
                    if self.mobjs[m].x == x && self.mobjs[m].y == y { return false; }
                }
            }
            return true;
        }
        let pm = self.players[pn].mo.unwrap();
        if !self.check_position(pm, x, y) { return false; }
        if self.bodyqueslot >= BODYQUESIZE {
            let old = self.bodyque[self.bodyqueslot % BODYQUESIZE];
            self.remove_mobj(old);
        }
        self.bodyque[self.bodyqueslot % BODYQUESIZE] = pm;
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        // DOS v1.9 / Chocolate: 'an' is signed, negative indices read finetangent (contiguous tables)
        let an = (snap_angle(mt.angle) as i32) >> ANGLETOFINESHIFT;
        let fz = self.sectors[self.subsectors[ss].sector].floorheight;
        let (xa, ya) = (fine_any(an + 2048), fine_any(an));
        let mo = self.spawn_mobj(x.wrapping_add(20i32.wrapping_mul(xa)), y.wrapping_add(20i32.wrapping_mul(ya)), fz, MT_TFOG);
        if self.players[self.consoleplayer].viewz != 1 { self.mobj_sound(mo, sfx_telept); }
        true
    }

    pub fn deathmatch_spawn_player(&mut self, pn: usize) {
        let selections = self.deathmatchstarts.len();
        if selections < 4 { crate::fatal(&format!("Only {} deathmatch spots, 4 required", selections)); }
        for _ in 0..20 {
            let i = (self.p_random() as usize) % selections;
            let mt = self.deathmatchstarts[i];
            if self.check_spot(pn, mt) {
                self.deathmatchstarts[i].type_ = (pn + 1) as i16;
                let mt = self.deathmatchstarts[i];
                self.spawn_player(mt);
                return;
            }
        }
        let mt = self.playerstarts[pn];
        self.spawn_player(mt);
    }
}

pub fn point_on_node_side(x: Fixed, y: Fixed, node: &Node) -> usize {
    if node.dx == 0 {
        if x <= node.x { return (node.dy > 0) as usize; }
        return (node.dy < 0) as usize;
    }
    if node.dy == 0 {
        if y <= node.y { return (node.dx < 0) as usize; }
        return (node.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    if ((node.dy ^ node.dx ^ dx ^ dy) as u32) & 0x80000000 != 0 {
        if ((node.dy ^ dx) as u32) & 0x80000000 != 0 { return 1; }
        return 0;
    }
    let left = fixed_mul(node.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, node.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}
