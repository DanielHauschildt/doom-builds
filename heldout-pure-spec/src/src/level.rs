//! Loading a map and starting a level (spec chapter 03 sections 2 and 3).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;
use crate::wad::*;

impl Game {
    pub fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        for p in self.players.iter_mut() {
            p.killcount = 0;
            p.itemcount = 0;
            p.secretcount = 0;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.start_level_sounds();
        // All objects and movers of the previous level are gone. References to them keep the
        // values that the objects had: keep those that a player may still look at.
        let mut kept = Vec::new();
        for i in 0..4 {
            let mut keep = |id: Option<Id>, mobjs: &[Mobj]| {
                id.map(|a| {
                    let mut m = mobjs[a as usize].clone();
                    m.removed = true;
                    m.target = None;
                    m.tracer = None;
                    kept.push(m);
                    kept.len() as Id - 1
                })
            };
            self.players[i].attacker = keep(self.players[i].attacker, &self.mobjs);
            self.players[i].mo = keep(self.players[i].mo, &self.mobjs);
        }
        self.mobjs = kept;
        self.movers.clear();
        self.order.clear();
        self.bodyque.clear();
        self.braintargets.clear();
        self.braintargeton = 0;
        self.tmthing = None;
        self.linetarget = None;
        self.shootthing = None;

        let name = if self.commercial() { format!("MAP{:02}", self.map) } else { format!("E{}M{}", self.episode, self.map) };
        let lump = self.wad.get(&name);
        self.leveltime = 0;
        if lump + 10 >= self.wad.lumps.len() {
            crate::fatal(&format!("map {} is incomplete", name));
        }
        self.load_map(lump);
        self.dmstarts.clear();
        self.startset = [false; 4];

        // things
        let d = self.wad.data(lump + 1).to_vec();
        for r in d.chunks_exact(10) {
            let t = MapThing { x: rd16(r, 0), y: rd16(r, 2), angle: rd16(r, 4), typ: rd16(r, 6), options: rd16(r, 8) };
            if !self.commercial() && matches!(t.typ, 64..=69 | 71 | 84 | 88 | 89) {
                break;
            }
            self.spawn_map_thing(t);
        }
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.ingame[i] {
                    self.players[i].mo = None;
                    self.deathmatch_spawn(i, true);
                }
            }
        } else {
            for i in 0..4 {
                if self.ingame[i] && !self.startset[i] {
                    crate::fatal(&format!("Player {} has no start in this level", i + 1));
                }
            }
        }
        self.respawnque.clear();
        self.spawn_specials();
    }

    fn load_map(&mut self, l: usize) {
        let fx = |v: i16| (v as i32) << 16;
        let w = &self.wad;
        self.vertices = w.data(l + 4).chunks_exact(4).map(|r| Vertex { x: fx(rd16(r, 0)), y: fx(rd16(r, 2)) }).collect();
        // sectors
        let mut sectors: Vec<Sector> = Vec::new();
        for r in w.data(l + 8).chunks_exact(26) {
            sectors.push(Sector {
                floor: fx(rd16(r, 0)),
                ceil: fx(rd16(r, 2)),
                floorpic: self.tex.flat_num(w, &r[4..12]),
                ceilpic: self.tex.flat_num(w, &r[12..20]),
                light: rd16(r, 20),
                special: rd16(r, 22),
                tag: rd16(r, 24),
                ..Default::default()
            });
        }
        self.nsec = sectors.len();
        self.sides = w
            .data(l + 3)
            .chunks_exact(30)
            .map(|r| Side {
                xoff: fx(rd16(r, 0)),
                yoff: fx(rd16(r, 2)),
                top: self.tex.texture_num(&r[4..12]),
                bottom: self.tex.texture_num(&r[12..20]),
                mid: self.tex.texture_num(&r[20..28]),
                sector: rd16(r, 28) as u16 as usize,
            })
            .collect();
        for s in &self.sides {
            if s.sector >= self.nsec {
                crate::fatal("a side refers to a missing sector");
            }
        }
        self.lines.clear();
        for r in w.data(l + 2).chunks_exact(14) {
            let v1 = self.vertices[rd16(r, 0) as u16 as usize];
            let v2 = self.vertices[rd16(r, 2) as u16 as usize];
            let (dx, dy) = (v2.x.wrapping_sub(v1.x), v2.y.wrapping_sub(v1.y));
            let side = [rd16(r, 10) as i32, rd16(r, 12) as i32];
            // -1 is "none"; everything else is an unsigned place in the list
            let side = side.map(|s| if s == -1 { -1 } else { s as u16 as i32 });
            if side[0] == -1 {
                crate::fatal("a line has no front side");
            }
            self.lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: rd16(r, 4) as i32,
                special: rd16(r, 6),
                tag: rd16(r, 8),
                side,
                bbox: [v1.y.max(v2.y), v1.y.min(v2.y), v1.x.min(v2.x), v1.x.max(v2.x)],
                slope: if dx == 0 {
                    Slope::Vertical
                } else if dy == 0 {
                    Slope::Horizontal
                } else if fdiv(dy, dx) > 0 {
                    Slope::Positive
                } else {
                    Slope::Negative
                },
                front: self.sides[side[0] as usize].sector,
                back: if side[1] != -1 { Some(self.sides[side[1] as usize].sector) } else { None },
                valid: 0,
            });
        }
        let nsec = self.nsec;
        self.segs = w
            .data(l + 5)
            .chunks_exact(12)
            .map(|r| {
                let line = rd16(r, 6) as u16 as usize;
                let s = (rd16(r, 8) & 1) as usize;
                let li = &self.lines[line];
                if li.side[s] == -1 {
                    crate::fatal("a wall piece belongs to a missing side");
                }
                Seg {
                    v1: self.vertices[rd16(r, 0) as u16 as usize],
                    v2: self.vertices[rd16(r, 2) as u16 as usize],
                    angle: (rd16(r, 4) as u16 as u32) << 16,
                    offset: fx(rd16(r, 10)),
                    side: li.side[s] as usize,
                    line,
                    front: self.sides[li.side[s] as usize].sector,
                    back: if li.flags & 4 == 0 {
                        None
                    } else if li.side[s ^ 1] == -1 {
                        Some(nsec)
                    } else {
                        Some(self.sides[li.side[s ^ 1] as usize].sector)
                    },
                }
            })
            .collect();
        self.subsectors = w
            .data(l + 6)
            .chunks_exact(4)
            .map(|r| {
                let first = rd16(r, 2) as u16 as usize;
                Subsector { num: rd16(r, 0) as u16 as usize, first, sector: self.segs.get(first).map_or(0, |s| s.front) }
            })
            .collect();
        self.nodes = w
            .data(l + 7)
            .chunks_exact(28)
            .map(|r| {
                let bb = |o: usize| [fx(rd16(r, o)), fx(rd16(r, o + 2)), fx(rd16(r, o + 4)), fx(rd16(r, o + 6))];
                Node {
                    x: fx(rd16(r, 0)),
                    y: fx(rd16(r, 2)),
                    dx: fx(rd16(r, 4)),
                    dy: fx(rd16(r, 6)),
                    bbox: [bb(8), bb(16)],
                    child: [rd16(r, 24) as u16, rd16(r, 26) as u16],
                }
            })
            .collect();
        // blockmap
        self.blockmap = w.data(l + 10).chunks_exact(2).map(|r| rd16(r, 0)).collect();
        if self.blockmap.len() < 4 {
            crate::fatal("the map has no blockmap");
        }
        self.borgx = fx(self.blockmap[0]);
        self.borgy = fx(self.blockmap[1]);
        self.bmapw = self.blockmap[2] as i32;
        self.bmaph = self.blockmap[3] as i32;
        self.blocklinks = vec![None; (self.bmapw.max(0) * self.bmaph.max(0)) as usize];

        // lists of lines
        for (i, li) in self.lines.iter().enumerate() {
            sectors[li.front].lines.push(i);
            if let Some(b) = li.back {
                if b != li.front {
                    sectors[b].lines.push(i);
                }
            }
        }
        self.longlines.clear();
        for s in sectors.iter_mut() {
            s.lstart = self.longlines.len();
            self.longlines.extend_from_slice(&s.lines);
            let (mut top, mut bottom, mut left, mut right) = (i32::MIN, i32::MAX, i32::MAX, i32::MIN);
            for &li in &s.lines {
                let li = &self.lines[li];
                for v in [li.v1, li.v2] {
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
            s.sx = right.wrapping_add(left) / 2;
            s.sy = top.wrapping_add(bottom) / 2;
            let r = 32 * FRACUNIT;
            s.blockbox = [
                (top.wrapping_sub(self.borgy).wrapping_add(r) >> 23).min(self.bmaph - 1),
                (bottom.wrapping_sub(self.borgy).wrapping_sub(r) >> 23).max(0),
                (left.wrapping_sub(self.borgx).wrapping_sub(r) >> 23).max(0),
                (right.wrapping_sub(self.borgx).wrapping_add(r) >> 23).min(self.bmapw - 1),
            ];
        }
        // the made-up back sector of two-sided wall pieces without another side
        sectors.push(Sector { floor: 1675863, ceil: 7341812, ..Default::default() });
        self.sectors = sectors;

        // sight table, with the bytes that follow it in the original's memory
        self.reject = w.data(l + 9).to_vec();
        let need = (nsec * nsec).div_ceil(8);
        if self.reject.len() < need {
            let mut pad = Vec::new();
            for v in [4 * self.longlines.len() as u32 + 24, 0, 50, 0x1d4a11] {
                pad.extend_from_slice(&v.to_le_bytes());
            }
            self.reject.extend_from_slice(&pad);
            if self.reject.len() < need {
                self.reject.resize(need, 0);
            }
        }
    }

    /// Sector that a point belongs to.
    pub fn sector_at(&self, x: i32, y: i32) -> usize {
        if self.nodes.is_empty() {
            return self.subsectors[0].sector;
        }
        let mut n = self.nodes.len() as u16 - 1;
        loop {
            let nd = &self.nodes[n as usize];
            let c = nd.child[point_on_node_side(x, y, nd.x, nd.y, nd.dx, nd.dy)];
            if c & 0x8000 != 0 {
                return self.subsectors[(c & 0x7fff) as usize].sector;
            }
            n = c;
        }
    }

    fn spawn_map_thing(&mut self, t: MapThing) {
        if t.typ == 11 {
            if self.dmstarts.len() < 10 {
                self.dmstarts.push(t);
            }
            return;
        }
        if t.typ <= 0 {
            return;
        }
        if t.typ <= 4 {
            let p = t.typ as usize - 1;
            self.playerstarts[p] = t;
            self.startset[p] = true;
            self.startever[p] = true;
            if self.deathmatch == 0 {
                self.spawn_player(p, t);
            }
            return;
        }
        let opt = t.options as i32;
        if !self.netgame && opt & 16 != 0 {
            return;
        }
        let bit = match self.skill {
            0 => 1,
            4 => 4,
            s => 1i32.wrapping_shl((s - 1) as u32),
        };
        // skill -1 ("-skill 0") asks for bit 30 of the sign-extended value
        let bit = if self.skill < 0 { 1 << 30 } else { bit };
        if opt & bit == 0 {
            return;
        }
        let typ = match self.infos.iter().position(|i| i.doomednum == t.typ as i32) {
            Some(i) => i,
            None => crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", t.typ, t.x, t.y)),
        };
        let fl = self.infos[typ].flags;
        if self.deathmatch != 0 && fl & MF_NOT_IN_DEATHMATCH != 0 {
            return;
        }
        if self.params.nomonsters && (typ == MT_LOST_SOUL || fl & MF_COUNTS_AS_KILL != 0) {
            return;
        }
        let z = if fl & MF_HANGS_FROM_CEILING != 0 { crate::mobj::ONCEILING } else { crate::mobj::ONFLOOR };
        let m = self.spawn_mobj((t.x as i32) << 16, (t.y as i32) << 16, z, typ);
        self.mm(m).spawnpoint = t;
        let tics = self.m(m).tics;
        if tics > 0 {
            let r = self.rnd();
            self.mm(m).tics = 1 + r % tics;
        }
        let f = self.m(m).flags;
        if f & MF_COUNTS_AS_KILL != 0 {
            self.totalkills += 1;
        }
        if f & MF_COUNTS_AS_ITEM != 0 {
            self.totalitems += 1;
        }
        self.mm(m).angle = map_angle(t.angle);
        if opt & 8 != 0 {
            self.mm(m).flags |= MF_AMBUSH;
        }
    }

    pub fn spawn_player(&mut self, p: usize, t: MapThing) {
        if !self.ingame[p] {
            return;
        }
        if self.players[p].life == Life::Reborn {
            self.player_reborn(p);
        }
        let m = self.spawn_mobj((t.x as i32) << 16, (t.y as i32) << 16, crate::mobj::ONFLOOR, MT_PLAYER);
        let health = self.players[p].health;
        {
            let mo = self.mm(m);
            mo.flags = mo.flags.wrapping_add((p as u32) << 26);
            mo.angle = map_angle(t.angle);
            mo.player = Some(p);
            mo.health = health;
        }
        let pl = &mut self.players[p];
        pl.mo = Some(m);
        pl.life = Life::Alive;
        pl.refire = 0;
        pl.message = None;
        pl.damagecount = 0;
        pl.bonuscount = 0;
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.viewheight = 41 * FRACUNIT;
        self.setup_psprites(p);
        if self.deathmatch != 0 {
            self.players[p].cards = [true; 6];
        }
        if p == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }
}

/// Side test for the dividing lines of the map (chapter 05 section 1.3). 0 is front (right).
#[inline]
pub fn point_on_node_side(x: i32, y: i32, nx: i32, ny: i32, ndx: i32, ndy: i32) -> usize {
    if ndx == 0 {
        return if x <= nx { (ndy > 0) as usize } else { (ndy < 0) as usize };
    }
    if ndy == 0 {
        return if y <= ny { (ndx < 0) as usize } else { (ndx > 0) as usize };
    }
    let dx = x.wrapping_sub(nx);
    let dy = y.wrapping_sub(ny);
    if (ndy ^ ndx ^ dx ^ dy) < 0 {
        return ((ndy ^ dx) < 0) as usize;
    }
    let left = fmul(ndy >> 16, dx);
    let right = fmul(dy, ndx >> 16);
    (right >= left) as usize
}
