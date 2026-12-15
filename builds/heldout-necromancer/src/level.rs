//! Map data and P_SetupLevel (spec ch03 §2-§4).
use crate::game::*;
use crate::math::*;
use crate::tables::*;
use crate::wad::rd16;

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;
pub const MAPBLOCKSHIFT: i32 = 23;
pub const MAXRADIUS: i32 = 32 * FRACUNIT;

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

pub const ST_HORIZONTAL: u8 = 0;
pub const ST_VERTICAL: u8 = 1;
pub const ST_POSITIVE: u8 = 2;
pub const ST_NEGATIVE: u8 = 3;

#[derive(Clone, Copy, Debug)]
pub struct Sector {
    pub floorheight: i32,
    pub ceilingheight: i32,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: usize,
    pub validcount: i32,
    pub thinglist: usize,
    pub specialdata: usize,
    pub blockbox: [i32; 4],
    pub soundorg: (i32, i32),
    /// start of this sector's lines in `Level::linebuf`
    pub lines: usize,
    pub linecount: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Side {
    pub textureoffset: i32,
    pub rowoffset: i32,
    pub toptexture: usize,
    pub bottomtexture: usize,
    pub midtexture: usize,
    pub sector: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub v1: (i32, i32),
    pub v2: (i32, i32),
    pub dx: i32,
    pub dy: i32,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub sidenum: [usize; 2],
    pub bbox: [i32; 4],
    pub slopetype: u8,
    pub front: usize,
    pub back: usize,
    pub validcount: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub v1: (i32, i32),
    pub v2: (i32, i32),
    pub offset: i32,
    pub angle: u32,
    pub side: usize,
    pub line: usize,
    pub front: usize,
    pub back: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Sub {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
    pub bbox: [[i32; 4]; 2],
    pub children: [usize; 2],
}

#[derive(Default)]
pub struct Level {
    pub vertexes: Vec<(i32, i32)>,
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subs: Vec<Sub>,
    pub nodes: Vec<Node>,
    pub linebuf: Vec<usize>,
    pub reject: Vec<u8>,
    pub blockmaplump: Vec<i16>,
    pub blocklinks: Vec<usize>,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub bmaporgx: i32,
    pub bmaporgy: i32,
}

/// R_PointOnSide
#[inline]
pub fn point_on_side(x: i32, y: i32, n: &Node) -> usize {
    if n.dx == 0 {
        return if x <= n.x { n.dy > 0 } else { n.dy < 0 } as usize;
    }
    if n.dy == 0 {
        return if y <= n.y { n.dx < 0 } else { n.dx > 0 } as usize;
    }
    let dx = x - n.x;
    let dy = y - n.y;
    if (n.dy ^ n.dx ^ dx ^ dy) < 0 {
        return ((n.dy ^ dx) < 0) as usize;
    }
    let left = fmul(n.dy >> 16, dx);
    let right = fmul(dy, n.dx >> 16);
    (right >= left) as usize
}

impl Level {
    pub fn point_in_subsector(&self, x: i32, y: i32) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut n = self.nodes.len() - 1;
        while n & 0x8000 == 0 {
            let node = &self.nodes[n];
            n = node.children[point_on_side(x, y, node)];
        }
        n & 0x7FFF
    }
    /// Lines of a sector, with entries past the end taken from the shared buffer (ch13 #32).
    pub fn sector_line(&self, s: usize, i: usize) -> Option<usize> {
        self.linebuf.get(self.sectors[s].lines + i).copied()
    }
}

fn add_to_box(b: &mut [i32; 4], (x, y): (i32, i32)) {
    if x < b[BOXLEFT] {
        b[BOXLEFT] = x;
    } else if x > b[BOXRIGHT] {
        b[BOXRIGHT] = x;
    }
    if y < b[BOXBOTTOM] {
        b[BOXBOTTOM] = y;
    } else if y > b[BOXTOP] {
        b[BOXTOP] = y;
    }
}

fn idx(v: i16) -> usize {
    if v == -1 {
        NIL
    } else {
        v as u16 as usize
    }
}

impl Game {
    pub fn map_name(&self) -> String {
        if self.commercial() {
            format!("MAP{:02}", self.gamemap)
        } else {
            format!("E{}M{}", self.gameepisode, self.gamemap)
        }
    }

    pub fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.partime = 180;
        for p in self.players.iter_mut() {
            p.killcount = 0;
            p.secretcount = 0;
            p.itemcount = 0;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.s_level_start();
        self.thinkers.clear();
        self.specs.clear();
        self.leveltime = 0;
        let label = self.wad.get(&self.map_name());
        self.lv = self.load_map(label);
        self.bodyqueslot = 0;
        self.dmstarts.clear();

        let things = self.wad.data(label + 1).to_vec();
        for t in things.chunks_exact(10) {
            let mt = MapThing {
                x: rd16(t, 0),
                y: rd16(t, 2),
                angle: rd16(t, 4),
                typ: rd16(t, 6),
                options: rd16(t, 8),
            };
            if !self.commercial() && matches!(mt.typ, 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84) {
                break;
            }
            self.spawn_map_thing(mt);
        }
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.playeringame[i] {
                    self.players[i].mo = NIL;
                    self.deathmatch_spawn_player(i);
                }
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.spawn_specials();
    }

    fn load_map(&mut self, label: usize) -> Level {
        let wad = &self.wad;
        let gfx = &self.gfx;
        let mut l = Level::default();
        if label + 10 >= wad.lumps.len() {
            panic!("P_SetupLevel: map lumps missing");
        }
        // BLOCKMAP
        l.blockmaplump = wad.data(label + 10).chunks_exact(2).map(|b| rd16(b, 0)).collect();
        l.bmaporgx = (l.blockmaplump[0] as i32) << 16;
        l.bmaporgy = (l.blockmaplump[1] as i32) << 16;
        l.bmapwidth = l.blockmaplump[2] as i32;
        l.bmapheight = l.blockmaplump[3] as i32;
        l.blocklinks = vec![NIL; (l.bmapwidth * l.bmapheight) as usize];
        // VERTEXES
        l.vertexes = wad
            .data(label + 4)
            .chunks_exact(4)
            .map(|v| ((rd16(v, 0) as i32) << 16, (rd16(v, 2) as i32) << 16))
            .collect();
        // SECTORS
        l.sectors = wad
            .data(label + 8)
            .chunks_exact(26)
            .map(|s| Sector {
                floorheight: (rd16(s, 0) as i32) << 16,
                ceilingheight: (rd16(s, 2) as i32) << 16,
                floorpic: gfx.flat_num(wad, &s[4..12]),
                ceilingpic: gfx.flat_num(wad, &s[12..20]),
                lightlevel: rd16(s, 20) as i32,
                special: rd16(s, 22) as i32,
                tag: rd16(s, 24) as i32,
                soundtraversed: 0,
                soundtarget: NIL,
                validcount: 0,
                thinglist: NIL,
                specialdata: NIL,
                blockbox: [0; 4],
                soundorg: (0, 0),
                lines: 0,
                linecount: 0,
            })
            .collect();
        // SIDEDEFS
        l.sides = wad
            .data(label + 3)
            .chunks_exact(30)
            .map(|s| Side {
                textureoffset: (rd16(s, 0) as i32) << 16,
                rowoffset: (rd16(s, 2) as i32) << 16,
                toptexture: gfx.texture_num(&s[4..12]),
                bottomtexture: gfx.texture_num(&s[12..20]),
                midtexture: gfx.texture_num(&s[20..28]),
                sector: rd16(s, 28) as u16 as usize,
            })
            .collect();
        // LINEDEFS
        l.lines = wad
            .data(label + 2)
            .chunks_exact(14)
            .map(|d| {
                let v1 = l.vertexes[rd16(d, 0) as u16 as usize];
                let v2 = l.vertexes[rd16(d, 2) as u16 as usize];
                let (dx, dy) = (v2.0 - v1.0, v2.1 - v1.1);
                let sidenum = [idx(rd16(d, 10)), idx(rd16(d, 12))];
                let sec = |s: usize| if s != NIL { l.sides[s].sector } else { NIL };
                Line {
                    v1,
                    v2,
                    dx,
                    dy,
                    flags: rd16(d, 4) as i32,
                    special: rd16(d, 6) as i32,
                    tag: rd16(d, 8) as i32,
                    sidenum,
                    bbox: [v1.1.max(v2.1), v1.1.min(v2.1), v1.0.min(v2.0), v1.0.max(v2.0)],
                    slopetype: if dx == 0 {
                        ST_VERTICAL
                    } else if dy == 0 {
                        ST_HORIZONTAL
                    } else if fdiv(dy, dx) > 0 {
                        ST_POSITIVE
                    } else {
                        ST_NEGATIVE
                    },
                    front: sec(sidenum[0]),
                    back: sec(sidenum[1]),
                    validcount: 0,
                }
            })
            .collect();
        // SSECTORS
        l.subs = wad
            .data(label + 6)
            .chunks_exact(4)
            .map(|s| Sub { sector: 0, numlines: rd16(s, 0) as usize, firstline: rd16(s, 2) as u16 as usize })
            .collect();
        // NODES
        l.nodes = wad
            .data(label + 7)
            .chunks_exact(28)
            .map(|n| {
                let f = |o: usize| (rd16(n, o) as i32) << 16;
                Node {
                    x: f(0),
                    y: f(2),
                    dx: f(4),
                    dy: f(6),
                    bbox: [[f(8), f(10), f(12), f(14)], [f(16), f(18), f(20), f(22)]],
                    children: [rd16(n, 24) as u16 as usize, rd16(n, 26) as u16 as usize],
                }
            })
            .collect();
        // SEGS
        l.segs = wad
            .data(label + 5)
            .chunks_exact(12)
            .map(|s| {
                let line = rd16(s, 6) as u16 as usize;
                let side = (rd16(s, 8) & 1) as usize;
                let ld = &l.lines[line];
                let sd = ld.sidenum[side];
                let other = ld.sidenum[side ^ 1];
                Seg {
                    v1: l.vertexes[rd16(s, 0) as u16 as usize],
                    v2: l.vertexes[rd16(s, 2) as u16 as usize],
                    angle: (rd16(s, 4) as i32 as u32) << 16,
                    line,
                    offset: (rd16(s, 10) as i32) << 16,
                    side: sd,
                    front: l.sides[sd].sector,
                    back: if ld.flags & ML_TWOSIDED != 0 && other != NIL { l.sides[other].sector } else { NIL },
                }
            })
            .collect();
        l.reject = wad.data(label + 9).to_vec();
        group_lines(&mut l);
        l
    }
}

fn group_lines(l: &mut Level) {
    for s in l.subs.iter_mut() {
        s.sector = l.sides[l.segs[s.firstline].side].sector;
    }
    let mut per: Vec<Vec<usize>> = vec![Vec::new(); l.sectors.len()];
    for (i, li) in l.lines.iter().enumerate() {
        if li.front != NIL {
            per[li.front].push(i);
        }
        if li.back != NIL && li.back != li.front {
            per[li.back].push(i);
        }
    }
    for (i, list) in per.iter().enumerate() {
        let mut b = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
        for &li in list {
            add_to_box(&mut b, l.lines[li].v1);
            add_to_box(&mut b, l.lines[li].v2);
        }
        let s = &mut l.sectors[i];
        s.lines = l.linebuf.len();
        s.linecount = list.len();
        l.linebuf.extend(list);
        s.soundorg = ((b[BOXRIGHT] + b[BOXLEFT]) / 2, (b[BOXTOP] + b[BOXBOTTOM]) / 2);
        let (ox, oy) = (l.bmaporgx, l.bmaporgy);
        s.blockbox[BOXTOP] = ((b[BOXTOP] - oy + MAXRADIUS) >> MAPBLOCKSHIFT).min(l.bmapheight - 1);
        s.blockbox[BOXBOTTOM] = ((b[BOXBOTTOM] - oy - MAXRADIUS) >> MAPBLOCKSHIFT).max(0);
        s.blockbox[BOXRIGHT] = ((b[BOXRIGHT] - ox + MAXRADIUS) >> MAPBLOCKSHIFT).min(l.bmapwidth - 1);
        s.blockbox[BOXLEFT] = ((b[BOXLEFT] - ox - MAXRADIUS) >> MAPBLOCKSHIFT).max(0);
    }
}

impl Game {
    pub fn spawn_map_thing(&mut self, mt: MapThing) {
        if mt.typ == 11 {
            if self.dmstarts.len() < 10 {
                self.dmstarts.push(mt);
            }
            return;
        }
        if mt.typ <= 4 {
            if mt.typ >= 1 {
                self.playerstarts[mt.typ as usize - 1] = mt;
                if self.deathmatch == 0 {
                    self.spawn_player(mt);
                }
            }
            return;
        }
        if !self.netgame && mt.options & 16 != 0 {
            return;
        }
        let bit = match self.gameskill {
            i32::MIN..=0 => 1,
            4 => 4,
            s => 1 << (s - 1),
        };
        if mt.options as i32 & bit == 0 {
            return;
        }
        let Some(i) = self.mobjinfo.iter().position(|m| m.doomednum == mt.typ as i32) else {
            panic!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.typ, mt.x, mt.y);
        };
        let f = self.mobjinfo[i].flags;
        if self.deathmatch != 0 && f & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == MT_SKULL || f & MF_COUNTKILL != 0) {
            return;
        }
        let z = if f & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let m = self.spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, z, i);
        self.mo[m].spawnpoint = mt;
        if self.mo[m].tics > 0 {
            let r = self.p_random();
            self.mo[m].tics = 1 + r % self.mo[m].tics;
        }
        if self.mo[m].flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if self.mo[m].flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        self.mo[m].angle = deg_to_angle(mt.angle);
        if mt.options & 8 != 0 {
            self.mo[m].flags |= MF_AMBUSH;
        }
    }

    pub fn spawn_player(&mut self, mt: MapThing) {
        let pn = mt.typ as usize - 1;
        if !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PST_REBORN {
            self.player_reborn(pn);
        }
        let m = self.spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, ONFLOORZ, MT_PLAYER);
        let mo = &mut self.mo[m];
        if mt.typ > 1 {
            mo.flags |= (mt.typ as i32 - 1) << MF_TRANSSHIFT;
        }
        mo.angle = deg_to_angle(mt.angle);
        mo.player = pn;
        mo.health = self.players[pn].health;
        let p = &mut self.players[pn];
        p.mo = m;
        p.playerstate = PST_LIVE;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.setup_psprites(pn);
        if self.deathmatch != 0 {
            self.players[pn].cards = [true; 6];
        }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }
}

