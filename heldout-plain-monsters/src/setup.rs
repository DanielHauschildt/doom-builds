//! Level loading (spec/03 §2-4).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;
use crate::wad::*;

impl Game {
    pub fn p_setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for p in &mut self.players {
            p.killcount = 0;
            p.secretcount = 0;
            p.itemcount = 0;
            // Objects of the previous level are gone: pointers to them are dangling.
            p.attacker = None;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.s_start();
        self.mobjs.clear();
        self.specs.clear();
        self.thinkers.clear();
        self.braintargets.clear();
        self.braintargeton = 0;
        let label = if self.commercial() { format!("MAP{:02}", self.gamemap) } else { format!("E{}M{}", self.gameepisode, self.gamemap) };
        let l = self.wad.get(&label);
        self.leveltime = 0;
        self.load_map(l);
        self.p_group_lines();
        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        // bodies of the old level must not be reused as "current body"
        for i in 0..MAXPLAYERS {
            self.players[i].mo = None;
        }
        for i in 0..self.things.len() {
            let mt = self.things[i];
            if !self.commercial() && matches!(mt.typ, 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84) {
                break;
            }
            self.p_spawn_map_thing(&mt);
        }
        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.g_deathmatch_spawn_player(i);
                }
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].mo.is_none() {
                fatal(&format!("no start for player {} on {label}", i + 1));
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.p_spawn_specials();
    }

    fn load_map(&mut self, l: usize) {
        let wad = &self.wad;
        let recs = |n: usize, sz: usize| wad.data(l + n).chunks_exact(sz);
        // BLOCKMAP
        let bm: Vec<i16> = recs(10, 2).map(|c| i16at(c, 0)).collect();
        if bm.len() < 4 {
            fatal("missing BLOCKMAP");
        }
        self.bmaporgx = (bm[0] as i32) << 16;
        self.bmaporgy = (bm[1] as i32) << 16;
        self.bmapwidth = bm[2] as i32;
        self.bmapheight = bm[3] as i32;
        self.blocklinks = vec![None; (self.bmapwidth * self.bmapheight).max(0) as usize];
        self.blockmaplump = bm;
        self.vertexes = recs(4, 4).map(|c| Vertex { x: (i16at(c, 0) as i32) << 16, y: (i16at(c, 2) as i32) << 16 }).collect();
        self.sectors = recs(8, 26)
            .map(|c| Sector {
                floorheight: (i16at(c, 0) as i32) << 16,
                ceilingheight: (i16at(c, 2) as i32) << 16,
                floorpic: self.res.flat_num(wad, &c[4..12]),
                ceilingpic: self.res.flat_num(wad, &c[12..20]),
                lightlevel: i16at(c, 20) as i32,
                special: i16at(c, 22) as i32,
                tag: i16at(c, 24) as i32,
                ..Default::default()
            })
            .collect();
        self.sides = recs(3, 30)
            .map(|c| Side {
                textureoffset: (i16at(c, 0) as i32) << 16,
                rowoffset: (i16at(c, 2) as i32) << 16,
                toptexture: self.res.texture_num8(&c[4..12]),
                bottomtexture: self.res.texture_num8(&c[12..20]),
                midtexture: self.res.texture_num8(&c[20..28]),
                sector: i16at(c, 28) as u16 as usize,
            })
            .collect();
        self.lines = recs(2, 14)
            .map(|c| {
                let v1 = self.vertexes[i16at(c, 0) as u16 as usize];
                let v2 = self.vertexes[i16at(c, 2) as u16 as usize];
                let (dx, dy) = (v2.x - v1.x, v2.y - v1.y);
                let sidenum = [i16at(c, 10) as i32, i16at(c, 12) as i32];
                let sec = |n: i32| if n != -1 { Some(self.sides[n as usize].sector) } else { None };
                Line {
                    v1,
                    v2,
                    dx,
                    dy,
                    flags: i16at(c, 4) as i32,
                    special: i16at(c, 6) as i32,
                    tag: i16at(c, 8) as i32,
                    sidenum,
                    bbox: [v1.y.max(v2.y), v1.y.min(v2.y), v1.x.min(v2.x), v1.x.max(v2.x)],
                    slope: if dx == 0 {
                        Slope::Vertical
                    } else if dy == 0 {
                        Slope::Horizontal
                    } else if fixed_div(dy, dx) > 0 {
                        Slope::Positive
                    } else {
                        Slope::Negative
                    },
                    front: sec(sidenum[0]),
                    back: sec(sidenum[1]),
                    validcount: 0,
                }
            })
            .collect();
        self.subsectors = recs(6, 4)
            .map(|c| Subsector { sector: 0, numlines: i16at(c, 0) as u16 as usize, firstline: i16at(c, 2) as u16 as usize })
            .collect();
        self.nodes = recs(7, 28)
            .map(|c| {
                let f = |o: usize| (i16at(c, o) as i32) << 16;
                let bb = |o: usize| [f(o), f(o + 2), f(o + 4), f(o + 6)];
                Node {
                    d: DivLine { x: f(0), y: f(2), dx: f(4), dy: f(6) },
                    bbox: [bb(8), bb(16)],
                    children: [i16at(c, 24) as u16, i16at(c, 26) as u16],
                }
            })
            .collect();
        self.segs = recs(5, 12)
            .map(|c| {
                let line = i16at(c, 6) as u16 as usize;
                let side = (i16at(c, 8) & 1) as usize;
                let ld = &self.lines[line];
                let sd = ld.sidenum[side].max(0) as usize;
                let back = if ld.flags & ML_TWOSIDED != 0 {
                    let o = ld.sidenum[side ^ 1];
                    if o >= 0 { Some(self.sides[o as usize].sector) } else { None }
                } else {
                    None
                };
                Seg {
                    v1: self.vertexes[i16at(c, 0) as u16 as usize],
                    v2: self.vertexes[i16at(c, 2) as u16 as usize],
                    angle: (i16at(c, 4) as u16 as u32) << 16,
                    offset: (i16at(c, 10) as i32) << 16,
                    side: sd,
                    line,
                    front: self.sides[sd].sector,
                    back,
                }
            })
            .collect();
        self.reject = wad.data(l + 9).to_vec();
        self.things = recs(1, 10)
            .map(|c| MapThing { x: i16at(c, 0), y: i16at(c, 2), angle: i16at(c, 4), typ: i16at(c, 6), options: i16at(c, 8) })
            .collect();
    }

    fn p_group_lines(&mut self) {
        for ss in &mut self.subsectors {
            ss.sector = self.segs[ss.firstline].front;
        }
        let mut per: Vec<Vec<usize>> = vec![vec![]; self.sectors.len()];
        for (i, li) in self.lines.iter().enumerate() {
            if let Some(f) = li.front {
                per[f].push(i);
            }
            if let Some(b) = li.back {
                if li.back != li.front {
                    per[b].push(i);
                }
            }
        }
        self.sec_lines.clear();
        const MAXRADIUS: i32 = 32 * FRACUNIT;
        for (s, list) in self.sectors.iter_mut().zip(per) {
            s.firstline = self.sec_lines.len();
            s.linecount = list.len();
            let mut b = clear_box();
            for &l in &list {
                add_to_box(&mut b, self.lines[l].v1.x, self.lines[l].v1.y);
                add_to_box(&mut b, self.lines[l].v2.x, self.lines[l].v2.y);
            }
            self.sec_lines.extend(list);
            s.soundorg = ((b[BOXRIGHT] + b[BOXLEFT]) / 2, (b[BOXTOP] + b[BOXBOTTOM]) / 2);
            s.blockbox[BOXTOP] = ((b[BOXTOP] - self.bmaporgy + MAXRADIUS) >> 23).min(self.bmapheight - 1);
            s.blockbox[BOXBOTTOM] = ((b[BOXBOTTOM] - self.bmaporgy - MAXRADIUS) >> 23).max(0);
            s.blockbox[BOXRIGHT] = ((b[BOXRIGHT] - self.bmaporgx + MAXRADIUS) >> 23).min(self.bmapwidth - 1);
            s.blockbox[BOXLEFT] = ((b[BOXLEFT] - self.bmaporgx - MAXRADIUS) >> 23).max(0);
        }
    }

    fn p_spawn_map_thing(&mut self, mt: &MapThing) {
        if mt.typ == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(*mt);
            }
            return;
        }
        if mt.typ <= 4 {
            if mt.typ <= 0 {
                return; // out-of-bounds write in the original; never in the IWADs
            }
            self.playerstarts[mt.typ as usize - 1] = *mt;
            if self.deathmatch == 0 {
                self.p_spawn_player(mt);
            }
            return;
        }
        if !self.netgame && mt.options & 16 != 0 {
            return;
        }
        let bit = match self.gameskill {
            SK_BABY => 1,
            SK_NIGHTMARE => 4,
            s => 1 << (s - 1),
        };
        if mt.options as i32 & bit == 0 {
            return;
        }
        let Some(i) = self.info.iter().position(|m| m.doomednum == mt.typ as i32) else {
            fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.typ, mt.x, mt.y));
        };
        let flags = self.info[i].flags;
        if self.deathmatch != 0 && flags & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i as i32 == MT_SKULL || flags & MF_COUNTKILL != 0) {
            return;
        }
        let z = if flags & MF_SPAWNCEILING != 0 { MAXINT } else { MININT };
        let mo = self.p_spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, z, i as i32);
        self.mobjs[mo].spawnpoint = *mt;
        if self.mobjs[mo].tics > 0 {
            let r = self.p_random();
            self.mobjs[mo].tics = 1 + r % self.mobjs[mo].tics;
        }
        let m = &mut self.mobjs[mo];
        if m.flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if m.flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        m.angle = snap_angle(mt.angle);
        if mt.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
    }

    pub fn p_spawn_player(&mut self, mt: &MapThing) {
        let n = mt.typ as usize - 1;
        if !self.playeringame[n] {
            return;
        }
        if self.players[n].playerstate == PST_REBORN {
            self.g_player_reborn(n);
        }
        let mo = self.p_spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, MININT, MT_PLAYER);
        let m = &mut self.mobjs[mo];
        if mt.typ > 1 {
            m.flags |= (mt.typ as i32 - 1) << MF_TRANSSHIFT;
        }
        m.angle = snap_angle(mt.angle);
        m.player = Some(n);
        let p = &mut self.players[n];
        m.health = p.health;
        p.mo = Some(mo);
        p.playerstate = PST_LIVE;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = 41 * FRACUNIT;
        self.p_setup_psprites(n);
        if self.deathmatch != 0 {
            self.players[n].cards = [true; 6];
        }
        if n == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }
}
