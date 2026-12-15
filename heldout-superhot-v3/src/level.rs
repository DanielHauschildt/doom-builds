//! Level loading (spec/03 sections 2-4).
use crate::game::Game;
use crate::math::*;
use crate::types::*;
use crate::wad::*;

const MAXRADIUS: i32 = 32 * FRACUNIT;

impl Game {
    pub fn p_setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        for p in &mut self.players {
            p.killcount = 0;
            p.itemcount = 0;
            p.secretcount = 0;
            p.mo = NIL; // the old arena goes away
            p.attacker = NIL;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.s_start_level();
        self.mo.clear();
        self.sp.clear();
        self.thinkers.clear();
        self.intercepts.clear();
        for m in [
            &mut self.tmthing,
            &mut self.linetarget,
            &mut self.shootthing,
            &mut self.slidemo,
            &mut self.usething,
            &mut self.bombspot,
            &mut self.bombsource,
            &mut self.soundtarget,
            &mut self.corpsehit,
        ] {
            *m = NIL;
        }
        self.braintargets.clear();
        let name = if self.mode == GameMode::Commercial {
            format!("MAP{:02}", self.gamemap)
        } else {
            format!("E{}M{}", self.gameepisode, self.gamemap)
        };
        let l = self.wad.num(&name);
        self.leveltime = 0;
        self.load_map(l);
        self.group_lines();
        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        self.load_things(l + 1);
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.playeringame[i] {
                    self.players[i].mo = NIL;
                    self.g_death_match_spawn_player(i);
                }
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.p_spawn_specials();
    }

    fn load_map(&mut self, label: usize) {
        let wad = &self.wad;
        let words = |l: usize| wad.data(l).chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect::<Vec<i16>>();
        self.blockmap = words(label + 10);
        self.bmaporgx = (self.blockmap[0] as i32) << 16;
        self.bmaporgy = (self.blockmap[1] as i32) << 16;
        self.bmapwidth = self.blockmap[2] as i32;
        self.bmapheight = self.blockmap[3] as i32;
        self.blocklinks = vec![NIL; (self.bmapwidth * self.bmapheight) as usize];

        self.vertexes = wad.data(label + 4).chunks_exact(4).map(|d| (i16le(d, 0) << 16, i16le(d, 2) << 16)).collect();
        self.sectors = wad
            .data(label + 8)
            .chunks_exact(26)
            .map(|d| Sector {
                floorheight: i16le(d, 0) << 16,
                ceilingheight: i16le(d, 2) << 16,
                floorpic: self.gfx.flat(wad, &name8(&d[4..12])),
                ceilingpic: self.gfx.flat(wad, &name8(&d[12..20])),
                lightlevel: i16le(d, 20),
                special: i16le(d, 22),
                tag: i16le(d, 24),
                thinglist: NIL,
                specialdata: NIL,
                soundtarget: NIL,
                ..Default::default()
            })
            .collect();
        self.sides = wad
            .data(label + 3)
            .chunks_exact(30)
            .map(|d| Side {
                textureoffset: i16le(d, 0) << 16,
                rowoffset: i16le(d, 2) << 16,
                toptexture: self.gfx.texture(&name8(&d[4..12])),
                bottomtexture: self.gfx.texture(&name8(&d[12..20])),
                midtexture: self.gfx.texture(&name8(&d[20..28])),
                sector: i16le(d, 28) as usize,
            })
            .collect();
        let sides = &self.sides;
        let vx = &self.vertexes;
        self.lines = wad
            .data(label + 2)
            .chunks_exact(14)
            .map(|d| {
                let (v1, v2) = (vx[i16le(d, 0) as usize], vx[i16le(d, 2) as usize]);
                let (dx, dy) = (v2.0 - v1.0, v2.1 - v1.1);
                let sidenum = [i16le(d, 10), i16le(d, 12)];
                let sec = |n: i32| if n != -1 { sides[n as usize].sector } else { NIL };
                Line {
                    v1,
                    v2,
                    dx,
                    dy,
                    flags: i16le(d, 4),
                    special: i16le(d, 6),
                    tag: i16le(d, 8),
                    sidenum,
                    bbox: [v1.1.max(v2.1), v1.1.min(v2.1), v1.0.min(v2.0), v1.0.max(v2.0)],
                    slopetype: if dx == 0 {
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
        self.subsectors = wad
            .data(label + 6)
            .chunks_exact(4)
            .map(|d| Subsector { sector: NIL, numlines: u16le(d, 0), firstline: u16le(d, 2) })
            .collect();
        self.nodes = wad
            .data(label + 7)
            .chunks_exact(28)
            .map(|d| {
                let f = |o: usize| i16le(d, o) << 16;
                Node {
                    l: Divline { x: f(0), y: f(2), dx: f(4), dy: f(6) },
                    bbox: [[f(8), f(10), f(12), f(14)], [f(16), f(18), f(20), f(22)]],
                    children: [u16le(d, 24), u16le(d, 26)],
                }
            })
            .collect();
        let lines = &self.lines;
        self.segs = wad
            .data(label + 5)
            .chunks_exact(12)
            .map(|d| {
                let line = i16le(d, 6) as usize;
                let side = i16le(d, 8) as usize;
                let ld = &lines[line];
                let sn = ld.sidenum[side] as usize;
                Seg {
                    v1: vx[i16le(d, 0) as usize],
                    v2: vx[i16le(d, 2) as usize],
                    offset: i16le(d, 10) << 16,
                    angle: (u16le(d, 4) as u32) << 16,
                    side: sn,
                    line,
                    front: sides[sn].sector,
                    back: if ld.flags & ML_TWOSIDED != 0 && ld.sidenum[side ^ 1] >= 0 {
                        sides[ld.sidenum[side ^ 1] as usize].sector
                    } else {
                        NIL
                    },
                }
            })
            .collect();
        self.reject = wad.data(label + 9).to_vec();
    }

    fn group_lines(&mut self) {
        for ss in &mut self.subsectors {
            ss.sector = self.sides[self.segs[ss.firstline].side].sector;
        }
        let mut per: Vec<Vec<usize>> = vec![Vec::new(); self.sectors.len()];
        for (i, l) in self.lines.iter().enumerate() {
            per[l.front].push(i);
            if l.back != NIL && l.back != l.front {
                per[l.back].push(i);
            }
        }
        self.linebuf.clear();
        for (s, list) in self.sectors.iter_mut().zip(per) {
            let mut b = clear_box();
            s.firstline = self.linebuf.len();
            s.linecount = list.len();
            for &i in &list {
                let l = &self.lines[i];
                add_to_box(&mut b, l.v1.0, l.v1.1);
                add_to_box(&mut b, l.v2.0, l.v2.1);
            }
            self.linebuf.extend(list);
            s.soundorg = (
                b[BOXRIGHT].wrapping_add(b[BOXLEFT]) / 2,
                b[BOXTOP].wrapping_add(b[BOXBOTTOM]) / 2,
            );
            s.blockbox = [
                ((b[BOXTOP] - self.bmaporgy + MAXRADIUS) >> 23).min(self.bmapheight - 1),
                ((b[BOXBOTTOM] - self.bmaporgy - MAXRADIUS) >> 23).max(0),
                ((b[BOXLEFT] - self.bmaporgx - MAXRADIUS) >> 23).max(0),
                ((b[BOXRIGHT] - self.bmaporgx + MAXRADIUS) >> 23).min(self.bmapwidth - 1),
            ];
        }
    }

    fn load_things(&mut self, lump: usize) {
        let things: Vec<MapThing> = self
            .wad
            .data(lump)
            .chunks_exact(10)
            .map(|d| MapThing {
                x: i16le(d, 0),
                y: i16le(d, 2),
                angle: i16le(d, 4),
                typ: i16le(d, 6),
                options: i16le(d, 8),
            })
            .collect();
        for mt in things {
            if self.mode != GameMode::Commercial && matches!(mt.typ, 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84) {
                break; // quirk: ends the whole list
            }
            self.p_spawn_map_thing(mt);
        }
    }
}
