//! Chapter 03 §2, §3 and chapter 04 §5: loading a map and filling it.
use crate::math::*;
use crate::tables::*;
use crate::wad::*;
use crate::*;

impl Game {
    pub fn map_name(&self) -> String {
        if self.doom2() { format!("MAP{:02}", self.map) } else { format!("E{}M{}", self.episode, self.map) }
    }
    /// Chapter 03 §3.
    pub fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        for p in self.players.iter_mut() {
            p.kills = 0;
            p.items = 0;
            p.secrets = 0;
        }
        self.players[self.localplayer].viewz = 1;
        self.sound_level_start();
        let name = self.map_name();
        let l = self.wad.find(&name).unwrap_or_else(|| fatal(format!("map {name} not found")));
        // A fresh numbering: references to objects of the old level count as removed.
        let base = self.obj.base.wrapping_add(self.obj.v.len() as u32);
        self.obj = Objs { v: Vec::new(), base };
        self.movers.clear();
        self.turns.clear();
        self.leveltime = 0;
        self.load_map(l);
        self.bodyqueslot = 0;
        self.bodyque.clear();
        self.dmstarts.clear();
        self.startseen = [false; 4];
        self.braintargets.clear();
        self.braintarget = 0;
        self.place_things(l + 1);
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.ingame[i] {
                    self.players[i].mo = NIL;
                    self.deathmatch_spawn(i);
                }
            }
        } else {
            for i in 0..4 {
                if self.ingame[i] && !self.startseen[i] {
                    fatal(format!("map {name} has no start for player {}", i + 1));
                }
            }
        }
        self.respawnque.clear();
        self.spawn_specials();
        self.level_starts = self.level_starts.wrapping_add(1);
    }

    fn load_map(&mut self, l: usize) {
        let wad = std::mem::take(&mut self.wad);
        let recs = |i: usize, size: usize| -> Vec<&[u8]> { wad.data(l + i).chunks_exact(size).collect() };
        let f = |d: &[u8], o: usize| i16le(d, o) as i32;
        // blockmap
        let bm = wad.data(l + 10);
        self.blockmap = bm.chunks_exact(2).map(|c| i16le(c, 0)).collect();
        if self.blockmap.len() < 4 {
            fatal("the map has no blockmap");
        }
        self.bmorgx = (self.blockmap[0] as i32) << 16;
        self.bmorgy = (self.blockmap[1] as i32) << 16;
        self.bmw = self.blockmap[2] as i32;
        self.bmh = self.blockmap[3] as i32;
        self.blocklinks = vec![NIL; (self.bmw.max(0) * self.bmh.max(0)) as usize];
        self.verts = recs(4, 4).iter().map(|d| Vertex { x: f(d, 0) << 16, y: f(d, 2) << 16 }).collect();
        self.sectors = recs(8, 26)
            .iter()
            .map(|d| Sector {
                floor: f(d, 0) << 16,
                ceil: f(d, 2) << 16,
                floorpic: self.res.flat(&wad, &d[4..12]),
                ceilpic: self.res.flat(&wad, &d[12..20]),
                light: i16le(d, 20),
                special: i16le(d, 22),
                tag: i16le(d, 24),
                noise: 0,
                heard: NIL,
                valid: 0,
                things: NIL,
                mover: None,
                first_line: 0,
                num_lines: 0,
                cx: 0,
                cy: 0,
                blockbox: [0; 4],
            })
            .collect();
        self.sides = recs(3, 30)
            .iter()
            .map(|d| Side {
                xoff: f(d, 0) << 16,
                yoff: f(d, 2) << 16,
                top: self.res.texture(&d[4..12]),
                bottom: self.res.texture(&d[12..20]),
                mid: self.res.texture(&d[20..28]),
                sector: f(d, 28) as u32,
            })
            .collect();
        self.lines = recs(2, 14)
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let (v1, v2) = (i16le(d, 0) as u16 as u32, i16le(d, 2) as u16 as u32);
                let (a, b) = (self.verts[v1 as usize], self.verts[v2 as usize]);
                let (dx, dy) = (b.x.wrapping_sub(a.x), b.y.wrapping_sub(a.y));
                let sd = |o| if i16le(d, o) == -1 { -1 } else { i16le(d, o) as u16 as i32 };
                let side = [sd(10), sd(12)];
                let sec = |s: i32| if s < 0 { -1 } else { self.sides[s as usize].sector as i32 };
                if side[0] < 0 {
                    fatal(format!("line {i} has no front side"));
                }
                Line {
                    v1,
                    v2,
                    x: a.x,
                    y: a.y,
                    dx,
                    dy,
                    flags: i16le(d, 4),
                    special: i16le(d, 6),
                    tag: i16le(d, 8),
                    side,
                    bbox: [a.y.max(b.y), a.y.min(b.y), a.x.min(b.x), a.x.max(b.x)],
                    slope: if dx == 0 {
                        Slope::Vertical
                    } else if dy == 0 {
                        Slope::Horizontal
                    } else if fdiv(dy, dx) > 0 {
                        Slope::Rising
                    } else {
                        Slope::Falling
                    },
                    front: sec(side[0]),
                    back: sec(side[1]),
                    valid: 0,
                }
            })
            .collect();
        self.segs = recs(5, 12)
            .iter()
            .map(|d| {
                let line = i16le(d, 6) as u16 as u32;
                let side = (i16le(d, 8) & 1) as usize;
                let ln = &self.lines[line as usize];
                let sd = ln.side[side];
                if sd < 0 {
                    fatal("a wall piece lies on a missing side");
                }
                let back = if ln.flags & ML_TWOSIDED != 0 {
                    let o = ln.side[side ^ 1];
                    if o < 0 { -2 } else { self.sides[o as usize].sector as i32 }
                } else {
                    -1
                };
                Seg {
                    v1: i16le(d, 0) as u16 as u32,
                    v2: i16le(d, 2) as u16 as u32,
                    angle: (i16le(d, 4) as u16 as u32) << 16,
                    line,
                    side: sd as u32,
                    offset: f(d, 10) << 16,
                    front: self.sides[sd as usize].sector,
                    back,
                }
            })
            .collect();
        self.ssecs = recs(6, 4)
            .iter()
            .map(|d| {
                let first = i16le(d, 2) as u16 as u32;
                Subsector { num: i16le(d, 0) as u16 as u32, first, sector: self.segs[first as usize].front }
            })
            .collect();
        self.nodes = recs(7, 28)
            .iter()
            .map(|d| {
                let b = |o| [f(d, o) << 16, f(d, o + 2) << 16, f(d, o + 4) << 16, f(d, o + 6) << 16];
                Node {
                    x: f(d, 0) << 16,
                    y: f(d, 2) << 16,
                    dx: f(d, 4) << 16,
                    dy: f(d, 6) << 16,
                    bbox: [b(8), b(16)],
                    child: [i16le(d, 24) as u16, i16le(d, 26) as u16],
                }
            })
            .collect();
        self.reject = wad.data(l + 9).to_vec();
        // lists of lines
        self.seclines.clear();
        let mut lists: Vec<Vec<u32>> = vec![Vec::new(); self.sectors.len()];
        for (i, ln) in self.lines.iter().enumerate() {
            lists[ln.front as usize].push(i as u32);
            if ln.back >= 0 && ln.back != ln.front {
                lists[ln.back as usize].push(i as u32);
            }
        }
        for (si, li) in lists.iter().enumerate() {
            let (mut w, mut e, mut s, mut n) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
            for &k in li {
                for v in [self.lines[k as usize].v1, self.lines[k as usize].v2] {
                    let v = self.verts[v as usize];
                    if v.x < w {
                        w = v.x
                    } else if v.x > e {
                        e = v.x
                    }
                    if v.y < s {
                        s = v.y
                    } else if v.y > n {
                        n = v.y
                    }
                }
            }
            let sec = &mut self.sectors[si];
            sec.first_line = self.seclines.len() as u32;
            sec.num_lines = li.len() as u32;
            self.seclines.extend_from_slice(li);
            if !li.is_empty() {
                sec.cx = w.wrapping_add(e) / 2;
                sec.cy = s.wrapping_add(n) / 2;
            }
            let r = 32 * U;
            let c = |v: i32, o: i32, d: i32| v.wrapping_sub(o).wrapping_add(d) >> 23;
            sec.blockbox = [
                c(n, self.bmorgy, r).min(self.bmh - 1),
                c(s, self.bmorgy, -r).max(0),
                c(w, self.bmorgx, -r).max(0),
                c(e, self.bmorgx, r).min(self.bmw - 1),
            ];
        }
        // sight table that is too short (§2.9)
        let need = (self.sectors.len() * self.sectors.len()).div_ceil(8);
        if self.reject.len() < need {
            let v: [u32; 4] = [4 * self.seclines.len() as u32 + 24, 0, 50, 0x1D4A11];
            let mut extra = v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
            extra.resize(extra.len().max(need - self.reject.len()), 0);
            extra.truncate(need - self.reject.len());
            self.reject.extend(extra);
        }
        self.wad = wad;
    }

    fn place_things(&mut self, l: usize) {
        let things: Vec<MapThing> = self
            .wad
            .data(l)
            .chunks_exact(10)
            .map(|d| MapThing { x: i16le(d, 0), y: i16le(d, 2), angle: i16le(d, 4), typ: i16le(d, 6), options: i16le(d, 8) })
            .collect();
        for t in things {
            if !self.doom2() && matches!(t.typ, 64..=69 | 71 | 84 | 88 | 89) {
                break;
            }
            self.spawn_map_thing(t);
        }
    }
    /// Chapter 04 §5.2.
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
            let i = t.typ as usize - 1;
            self.playerstarts[i] = t;
            self.startseen[i] = true;
            if self.deathmatch == 0 {
                self.spawn_player(t);
            }
            return;
        }
        if !self.netgame && t.options & 16 != 0 {
            return;
        }
        let bit: i32 = match self.skill {
            -1 => 1 << 30,
            0 => 1,
            4 => 4,
            s => 1 << (s - 1),
        };
        if t.options as i32 & bit == 0 {
            return;
        }
        let Some(ty) = self.info.iter().position(|i| i.doomednum == t.typ as i32) else {
            fatal(format!("unknown thing number {} at ({}, {})", t.typ, t.x, t.y))
        };
        let inf = self.info[ty];
        if self.deathmatch != 0 && inf.flags & MF_NOT_IN_DEATHMATCH != 0 {
            return;
        }
        if self.opt.nomonsters && (ty as i32 == MT_LOST_SOUL || inf.flags & MF_COUNTS_AS_KILL != 0) {
            return;
        }
        let z = if inf.flags & MF_HANGS_FROM_CEILING != 0 { crate::mobj::ONCEILING } else { crate::mobj::ONFLOOR };
        let m = self.spawn((t.x as i32) << 16, (t.y as i32) << 16, z, ty as i32);
        self.obj[m].spawn = t;
        if self.obj[m].tics > 0 {
            let d = self.draw();
            self.obj[m].tics = 1 + d % self.obj[m].tics;
        }
        if inf.flags & MF_COUNTS_AS_KILL != 0 {
            self.totalkills += 1;
        }
        if inf.flags & MF_COUNTS_AS_ITEM != 0 {
            self.totalitems += 1;
        }
        self.obj[m].angle = thing_angle(t.angle);
        if t.options & 8 != 0 {
            self.obj[m].flags |= MF_AMBUSH;
        }
    }
    pub fn subsector_at(&self, x: i32, y: i32) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut n = self.nodes.len() - 1;
        loop {
            let nd = &self.nodes[n];
            let c = nd.child[crate::map::side_of_node(x, y, nd)];
            if c & 0x8000 != 0 {
                return (c & 0x7fff) as usize;
            }
            n = c as usize;
        }
    }
    pub fn sector_at(&self, x: i32, y: i32) -> usize {
        self.ssecs[self.subsector_at(x, y)].sector as usize
    }
}
pub fn thing_angle(a: i16) -> u32 {
    ANG45.wrapping_mul((a as i32 / 45) as u32)
}
