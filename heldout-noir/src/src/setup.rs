//! Level setup (spec 03 §2-4).
use crate::fatal;
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;
use crate::wad::*;

const MAXRADIUS: i32 = 32 * FRACUNIT;

impl Game {
    pub fn p_setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.partime = 180;
        for p in self.players.iter_mut() {
            p.killcount = 0;
            p.secretcount = 0;
            p.itemcount = 0;
            // mobjs of the previous level are freed
            p.mo = NIL;
            p.attacker = NIL;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.s_start();
        self.mo.clear();
        self.specials.clear();
        self.thinkers.clear();
        self.soundtarget = NIL;
        self.corpsehit = NIL;
        self.braintargets.clear();
        self.braintargeton = 0;
        let name = if self.commercial() {
            format!("MAP{:02}", self.gamemap)
        } else {
            format!("E{}M{}", self.gameepisode, self.gamemap)
        };
        let label = self.res.wad.get(&name);
        self.leveltime = 0;
        let res = self.res.clone();
        let w = &res.wad;
        if label + 10 >= w.lumps.len() {
            fatal("P_SetupLevel: truncated map");
        }
        // BLOCKMAP
        let d = w.data(label + 10);
        self.blockmaplump = (0..d.len() / 2).map(|i| i16le(d, i * 2) as i16).collect();
        if self.blockmaplump.len() < 4 {
            fatal("P_LoadBlockMap: missing blockmap");
        }
        self.bmaporgx = (self.blockmaplump[0] as i32) << 16;
        self.bmaporgy = (self.blockmaplump[1] as i32) << 16;
        self.bmapwidth = self.blockmaplump[2] as i32;
        self.bmapheight = self.blockmaplump[3] as i32;
        self.blocklinks = vec![NIL; (self.bmapwidth * self.bmapheight) as usize];
        // VERTEXES
        let d = w.data(label + 4);
        self.vertexes = d.chunks_exact(4).map(|c| (i16le(c, 0) << 16, i16le(c, 2) << 16)).collect();
        // SECTORS
        let d = w.data(label + 8);
        self.sectors = d
            .chunks_exact(26)
            .map(|c| Sector {
                floorheight: i16le(c, 0) << 16,
                ceilingheight: i16le(c, 2) << 16,
                floorpic: res.flat(&c[4..12]),
                ceilingpic: res.flat(&c[12..20]),
                lightlevel: i16le(c, 20),
                special: i16le(c, 22),
                tag: i16le(c, 24),
                thinglist: NIL,
                soundtarget: NIL,
                specialdata: NIL,
                ..Default::default()
            })
            .collect();
        // SIDEDEFS
        let d = w.data(label + 3);
        self.sides = d
            .chunks_exact(30)
            .map(|c| Side {
                textureoffset: i16le(c, 0) << 16,
                rowoffset: i16le(c, 2) << 16,
                top: res.texture(&c[4..12]),
                bottom: res.texture(&c[12..20]),
                mid: res.texture(&c[20..28]),
                sector: u16le(c, 28),
            })
            .collect();
        // LINEDEFS
        let d = w.data(label + 2);
        let sd = |v: i32| if v == -1 { NIL } else { v as u16 as usize };
        self.lines = d
            .chunks_exact(14)
            .map(|c| {
                let (v1, v2) = (u16le(c, 0), u16le(c, 2));
                let ((x1, y1), (x2, y2)) = (self.vertexes[v1], self.vertexes[v2]);
                let (dx, dy) = (x2 - x1, y2 - y1);
                let slope = if dx == 0 {
                    Slope::Vertical
                } else if dy == 0 {
                    Slope::Horizontal
                } else if fdiv(dy, dx) > 0 {
                    Slope::Positive
                } else {
                    Slope::Negative
                };
                let side = [sd(i16le(c, 10)), sd(i16le(c, 12))];
                let sec = |s: usize| if s == NIL { NIL } else { self.sides[s].sector };
                let mut bbox = [0; 4];
                bbox[BOXLEFT] = x1.min(x2);
                bbox[BOXRIGHT] = x1.max(x2);
                bbox[BOXBOTTOM] = y1.min(y2);
                bbox[BOXTOP] = y1.max(y2);
                Line {
                    v1, v2, x1, y1, x2, y2, dx, dy, flags: i16le(c, 4), special: i16le(c, 6), tag: i16le(c, 8), side, bbox,
                    slope, front: sec(side[0]), back: sec(side[1]), validcount: 0,
                }
            })
            .collect();
        // SSECTORS
        let d = w.data(label + 6);
        self.subsectors =
            d.chunks_exact(4).map(|c| Subsector { sector: 0, numsegs: u16le(c, 0), firstseg: u16le(c, 2) }).collect();
        // NODES
        let d = w.data(label + 7);
        self.nodes = d
            .chunks_exact(28)
            .map(|c| {
                let b = |o: usize| [i16le(c, o) << 16, i16le(c, o + 2) << 16, i16le(c, o + 4) << 16, i16le(c, o + 6) << 16];
                Node {
                    x: i16le(c, 0) << 16,
                    y: i16le(c, 2) << 16,
                    dx: i16le(c, 4) << 16,
                    dy: i16le(c, 6) << 16,
                    bbox: [b(8), b(16)],
                    children: [u16le(c, 24), u16le(c, 26)],
                }
            })
            .collect();
        // SEGS
        let d = w.data(label + 5);
        self.segs = d
            .chunks_exact(12)
            .map(|c| {
                let ((x1, y1), (x2, y2)) = (self.vertexes[u16le(c, 0)], self.vertexes[u16le(c, 2)]);
                let line = u16le(c, 6);
                let l = &self.lines[line];
                let s = u16le(c, 8) & 1;
                let side = l.side[s];
                let other = l.side[s ^ 1];
                Seg {
                    x1, y1, x2, y2,
                    angle: (i16le(c, 4) as u32) << 16,
                    offset: i16le(c, 10) << 16,
                    side,
                    line,
                    front: self.sides[side].sector,
                    back: if l.flags & ML_TWOSIDED != 0 && other != NIL { self.sides[other].sector } else { NIL },
                }
            })
            .collect();
        self.reject = w.data(label + 9).to_vec();
        let need = (self.sectors.len() * self.sectors.len() + 7) / 8;
        if self.reject.len() < need {
            self.reject.resize(need, 0);
        }
        self.p_group_lines();
        self.bodyqueslot = 0;
        self.dmstarts.clear();
        self.p_load_things(label + 1);
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.playeringame[i] {
                    self.players[i].mo = NIL;
                    self.g_deathmatch_spawn_player(i);
                }
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.p_spawn_specials();
    }

    fn p_group_lines(&mut self) {
        for i in 0..self.subsectors.len() {
            let s = &self.segs[self.subsectors[i].firstseg];
            self.subsectors[i].sector = self.sides[s.side].sector;
        }
        let n = self.sectors.len();
        let mut lists: Vec<Vec<usize>> = vec![vec![]; n];
        for (i, l) in self.lines.iter().enumerate() {
            if l.front != NIL {
                lists[l.front].push(i);
            }
            if l.back != NIL && l.back != l.front {
                lists[l.back].push(i);
            }
        }
        self.linebuffer.clear();
        for (i, list) in lists.iter().enumerate() {
            let mut b = CLEARBOX;
            for &l in list {
                let l = &self.lines[l];
                add_to_box(&mut b, l.x1, l.y1);
                add_to_box(&mut b, l.x2, l.y2);
            }
            let s = &mut self.sectors[i];
            s.firstline = self.linebuffer.len();
            s.linecount = list.len();
            self.linebuffer.extend(list);
            s.soundorg = ((b[BOXRIGHT] + b[BOXLEFT]) / 2, (b[BOXTOP] + b[BOXBOTTOM]) / 2);
            s.blockbox[BOXTOP] = ((b[BOXTOP] - self.bmaporgy + MAXRADIUS) >> 23).min(self.bmapheight - 1);
            s.blockbox[BOXBOTTOM] = ((b[BOXBOTTOM] - self.bmaporgy - MAXRADIUS) >> 23).max(0);
            s.blockbox[BOXRIGHT] = ((b[BOXRIGHT] - self.bmaporgx + MAXRADIUS) >> 23).min(self.bmapwidth - 1);
            s.blockbox[BOXLEFT] = ((b[BOXLEFT] - self.bmaporgx - MAXRADIUS) >> 23).max(0);
        }
    }

    fn p_load_things(&mut self, lump: usize) {
        let res = self.res.clone();
        for c in res.wad.data(lump).chunks_exact(10) {
            let f = |o| i16le(c, o) as i16;
            let mt = MapThing { x: f(0), y: f(2), angle: f(4), typ: f(6), options: f(8) };
            if !self.commercial() && matches!(mt.typ, 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84) {
                break;
            }
            self.p_spawn_map_thing(mt);
        }
    }

    fn p_spawn_map_thing(&mut self, mt: MapThing) {
        if mt.typ == 11 {
            if self.dmstarts.len() < 10 {
                self.dmstarts.push(mt);
            }
            return;
        }
        if mt.typ <= 4 {
            if mt.typ <= 0 {
                return; // out-of-bounds start in the original; never in IWADs
            }
            self.playerstarts[mt.typ as usize - 1] = mt;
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
        let Some(i) = self.mobjinfo.iter().position(|m| m.doomednum == mt.typ as i32) else {
            fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.typ, mt.x, mt.y));
        };
        let flags = self.mobjinfo[i].flags;
        if self.deathmatch != 0 && flags & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == MT_SKULL || flags & MF_COUNTKILL != 0) {
            return;
        }
        let z = if flags & MF_SPAWNCEILING != 0 { i32::MAX } else { i32::MIN };
        let m = self.p_spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, z, i);
        self.mo[m].spawnpoint = mt;
        if self.mo[m].tics > 0 {
            let r = self.p_random();
            self.mo[m].tics = 1 + r % self.mo[m].tics;
        }
        let o = &mut self.mo[m];
        if o.flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if o.flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        o.angle = thing_angle(mt.angle);
        if mt.options & 8 != 0 {
            o.flags |= MF_AMBUSH;
        }
    }

    pub fn p_spawn_player(&mut self, mt: MapThing) {
        let pn = (mt.typ - 1) as usize;
        if pn >= 4 || !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PST_REBORN {
            self.g_player_reborn(pn);
        }
        let m = self.p_spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, i32::MIN, MT_PLAYER);
        let o = &mut self.mo[m];
        if mt.typ > 1 {
            o.flags |= (mt.typ as i32 - 1) << MF_TRANSSHIFT;
        }
        o.angle = thing_angle(mt.angle);
        o.player = pn;
        let p = &mut self.players[pn];
        o.health = p.health;
        p.mo = m;
        p.playerstate = PST_LIVE;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.p_setup_psprites(pn);
        if self.deathmatch != 0 {
            self.players[pn].cards = [true; 6];
        }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }
}
