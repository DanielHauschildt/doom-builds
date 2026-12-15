//! Level start (chapter 03)
use crate::data::*;
use crate::fatal;
use crate::game::*;
use crate::wad::*;

impl Game {
    // ---------------------------------------------------------- names of textures and flats
    pub fn init_pictures(&mut self) {
        let mut n = 0;
        for lump in ["TEXTURE1", "TEXTURE2"] {
            let Some(l) = self.wad.check(lump) else {
                if lump == "TEXTURE1" {
                    fatal("TEXTURE1 missing")
                }
                continue;
            };
            let b = self.wad.data(l);
            let cnt = i32at(b, 0);
            for i in 0..cnt as usize {
                let o = i32at(b, 4 + 4 * i);
                if o as usize > b.len() {
                    fatal("R_InitTextures: bad texture directory");
                }
                let o = o as usize;
                self.texnames.push(normb(&b[o..o + 8]));
                self.texheight.push(i16at(b, o + 14) << 16);
                n += 1;
            }
        }
        self.firstflat = self.wad.num("F_START") + 1;
        self.numflats = self.wad.num("F_END") - self.firstflat;
        self.skyflat = self.flat_num(&norm("F_SKY1"));
        self.textrans = (0..n + 1).collect();
        self.flattrans = (0..self.numflats as i32 + 1).collect();
        for i in 0..self.d.anims.len() {
            let (flat, f, l) = (self.d.anims[i].flat, norm(&self.d.anims[i].first), norm(&self.d.anims[i].last));
            let (a, b) = if flat {
                if self.wad.check8(&f).is_none() {
                    continue;
                }
                (self.flat_num(&f), self.flat_num(&l))
            } else {
                if self.tex_check(&f) == -1 {
                    continue;
                }
                (self.tex_num(&f), self.tex_num(&l))
            };
            if b - a + 1 < 2 {
                fatal("P_InitPicAnims: bad cycle");
            }
            self.animlist.push((flat, a, b - a + 1));
        }
        let grp = match self.edition {
            Edition::Shareware => 1,
            Edition::Commercial => 3,
            _ => 2,
        };
        let sw: Vec<(String, String)> = self.d.switches.iter().filter(|s| s.2 <= grp).map(|s| (s.0.clone(), s.1.clone())).collect();
        for (a, b) in sw {
            let (a, b) = (self.tex_num(&norm(&a)), self.tex_num(&norm(&b)));
            self.switchlist.push(a);
            self.switchlist.push(b);
        }
    }
    pub fn tex_check(&self, n: &[u8; 8]) -> i32 {
        if n[0] == b'-' {
            return 0;
        }
        self.texnames.iter().position(|t| t == n).map_or(-1, |p| p as i32)
    }
    pub fn tex_num(&self, n: &[u8; 8]) -> i32 {
        let t = self.tex_check(n);
        if t < 0 {
            fatal(&format!("R_TextureNumForName: {} not found", String::from_utf8_lossy(n)));
        }
        t
    }
    pub fn flat_num(&self, n: &[u8; 8]) -> i32 {
        match self.wad.check8(n) {
            Some(l) => l as i32 - self.firstflat as i32,
            None => fatal(&format!("R_FlatNumForName: {} not found", String::from_utf8_lossy(n))),
        }
    }

    // ---------------------------------------------------------- level start
    pub fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wbs.partime = 180;
        for p in self.players.iter_mut() {
            p.kills = 0;
            p.items = 0;
            p.secrets = 0;
            p.mo = NONE;
            p.attacker = NONE;
        }
        let c = self.consoleplayer;
        self.players[c].viewz = 1;
        self.snd.stop_all();
        self.level_music();
        self.mobjs.clear();
        self.movers.clear();
        self.thinkers.clear();
        self.tmthing = NONE;
        self.linetarget = NONE;
        self.ceilingline = NONE;
        self.braintargets.clear();
        self.braintargeton = 0;
        let name = self.mapname();
        let lump = self.wad.num(&name);
        self.leveltime = 0;
        self.load_map(lump);
        self.bodyque.clear();
        self.dmstarts.clear();
        // things
        let b = self.wad.data(lump + 1).to_vec();
        for i in 0..b.len() / 10 {
            let o = i * 10;
            let mt = MapThing {
                x: i16at(&b, o) as i16,
                y: i16at(&b, o + 2) as i16,
                angle: i16at(&b, o + 4) as i16,
                typ: i16at(&b, o + 6) as i16,
                options: i16at(&b, o + 8) as i16,
            };
            if !self.doom2() && matches!(mt.typ, 64..=69 | 71 | 84 | 88 | 89) && mt.typ != 70 {
                break;
            }
            self.spawn_map_thing(&mt);
        }
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.playeringame[i] {
                    self.players[i].mo = NONE;
                    self.deathmatch_spawn(i, true);
                }
            }
        } else {
            for i in 0..4 {
                if self.playeringame[i] && self.players[i].mo == NONE {
                    fatal(&format!("P_SetupLevel: player {} has no start", i + 1));
                }
            }
        }
        self.itemque.clear();
        self.spawn_specials();
    }

    fn load_map(&mut self, lump: usize) {
        let mut l = Level::default();
        let fx = |b: &[u8], o: usize| i16at(b, o) << 16;
        let name8 = |b: &[u8], o: usize| normb(&b[o..o + 8]);
        {
            let b = self.wad.data(lump + 4);
            l.vertexes = (0..b.len() / 4).map(|i| (fx(b, i * 4), fx(b, i * 4 + 2))).collect();
            let b = self.wad.data(lump + 8);
            for i in 0..b.len() / 26 {
                let o = i * 26;
                l.sectors.push(Sector {
                    floor: fx(b, o),
                    ceil: fx(b, o + 2),
                    floorpic: self.flat_num(&name8(b, o + 4)),
                    ceilpic: self.flat_num(&name8(b, o + 12)),
                    light: i16at(b, o + 20),
                    special: i16at(b, o + 22),
                    tag: i16at(b, o + 24),
                    soundtarget: NONE,
                    things: NONE,
                    mover: NONE,
                    ..Default::default()
                });
            }
            l.numsectors = l.sectors.len();
            l.sectors.push(Sector { floor: 1675863, ceil: 7341812, soundtarget: NONE, things: NONE, mover: NONE, ..Default::default() });
            let b = self.wad.data(lump + 3);
            // texture names by hash, first one wins
            let mut idx = std::collections::HashMap::new();
            for (i, n) in self.texnames.iter().enumerate() {
                idx.entry(*n).or_insert(i as i32);
            }
            let tx = |b: &[u8], o: usize| -> i32 {
                let n = name8(b, o);
                if n[0] == b'-' {
                    return 0;
                }
                *idx.get(&n).unwrap_or_else(|| fatal(&format!("R_TextureNumForName: {} not found", String::from_utf8_lossy(&n))))
            };
            for i in 0..b.len() / 30 {
                let o = i * 30;
                l.sides.push(Side {
                    xoff: fx(b, o),
                    yoff: fx(b, o + 2),
                    top: tx(b, o + 4),
                    bottom: tx(b, o + 12),
                    mid: tx(b, o + 20),
                    sector: i16at(b, o + 28) as u16 as usize,
                });
            }
            let b = self.wad.data(lump + 2);
            for i in 0..b.len() / 14 {
                let o = i * 14;
                let v1 = l.vertexes[i16at(b, o) as u16 as usize];
                let v2 = l.vertexes[i16at(b, o + 2) as u16 as usize];
                let (dx, dy) = (v2.0.wrapping_sub(v1.0), v2.1.wrapping_sub(v1.1));
                let sides = [i16at(b, o + 10), i16at(b, o + 12)];
                let slope = if dx == 0 {
                    ST_VERT
                } else if dy == 0 {
                    ST_HORIZ
                } else if fdiv(dy, dx) > 0 {
                    ST_POS
                } else {
                    ST_NEG
                };
                let sec = |s: i32| -> i32 {
                    if s == -1 {
                        NONE
                    } else {
                        l.sides[s as u16 as usize].sector as i32
                    }
                };
                if sides[0] == -1 {
                    fatal(&format!("line {i} has no front side"));
                }
                l.lines.push(Line {
                    v1,
                    v2,
                    dx,
                    dy,
                    flags: i16at(b, o + 4),
                    special: i16at(b, o + 6),
                    tag: i16at(b, o + 8),
                    sides,
                    bbox: [v1.1.max(v2.1), v1.1.min(v2.1), v1.0.min(v2.0), v1.0.max(v2.0)],
                    slope,
                    front: sec(sides[0]),
                    back: sec(sides[1]),
                    valid: 0,
                });
            }
            let b = self.wad.data(lump + 5);
            for i in 0..b.len() / 12 {
                let o = i * 12;
                let line = i16at(b, o + 6) as u16 as usize;
                let side = (i16at(b, o + 8) & 1) as usize;
                let ln = l.lines[line];
                let sd = ln.sides[side];
                if sd == -1 {
                    fatal(&format!("seg {i} on a side that doesn't exist"));
                }
                let back = if ln.flags & ML_TWOSIDED != 0 {
                    let o = ln.sides[side ^ 1];
                    if o == -1 {
                        l.numsectors as i32
                    } else {
                        l.sides[o as u16 as usize].sector as i32
                    }
                } else {
                    NONE
                };
                l.segs.push(Seg {
                    v1: l.vertexes[i16at(b, o) as u16 as usize],
                    v2: l.vertexes[i16at(b, o + 2) as u16 as usize],
                    angle: (i16at(b, o + 4) as u32) << 16,
                    offset: fx(b, o + 10),
                    line,
                    sidedef: sd as u16 as usize,
                    front: l.sides[sd as u16 as usize].sector,
                    back,
                });
            }
            let b = self.wad.data(lump + 6);
            for i in 0..b.len() / 4 {
                let num = i16at(b, i * 4) as u16 as usize;
                let first = i16at(b, i * 4 + 2) as u16 as usize;
                l.subsectors.push(Subsector { sector: l.segs[first].front, num, first });
            }
            let b = self.wad.data(lump + 7);
            for i in 0..b.len() / 28 {
                let o = i * 28;
                let bx = |p: usize| [fx(b, o + p), fx(b, o + p + 2), fx(b, o + p + 4), fx(b, o + p + 6)];
                l.nodes.push(Node {
                    x: fx(b, o),
                    y: fx(b, o + 2),
                    dx: fx(b, o + 4),
                    dy: fx(b, o + 6),
                    bbox: [bx(8), bx(16)],
                    child: [i16at(b, o + 24) as u16 as u32, i16at(b, o + 26) as u16 as u32],
                });
            }
            l.reject = self.wad.data(lump + 9).to_vec();
            let b = self.wad.data(lump + 10);
            l.blockmap = (0..b.len() / 2).map(|i| i16at(b, i * 2)).collect();
        }
        l.bmorgx = l.blockmap[0] << 16;
        l.bmorgy = l.blockmap[1] << 16;
        l.bmwidth = l.blockmap[2];
        l.bmheight = l.blockmap[3];
        l.blocklinks = vec![NONE; (l.bmwidth * l.bmheight).max(0) as usize];
        // sector line lists
        for s in 0..l.numsectors {
            let first = l.seclines.len();
            for (i, ln) in l.lines.iter().enumerate() {
                if ln.front == s as i32 || ln.back == s as i32 {
                    l.seclines.push(i);
                }
            }
            let count = l.seclines.len() - first;
            let (mut top, mut bottom, mut left, mut right) = (i32::MIN, i32::MAX, i32::MAX, i32::MIN);
            for &i in &l.seclines[first..] {
                for (x, y) in [l.lines[i].v1, l.lines[i].v2] {
                    if x < left {
                        left = x
                    } else if x > right {
                        right = x
                    }
                    if y < bottom {
                        bottom = y
                    } else if y > top {
                        top = y
                    }
                }
            }
            let sec = &mut l.sectors[s];
            sec.first = first;
            sec.count = count;
            sec.soundorg = (right.wrapping_add(left) / 2, top.wrapping_add(bottom) / 2);
            let r = 32 * FU;
            sec.blockbox = [
                (top.wrapping_sub(l.bmorgy).wrapping_add(r) >> 23).min(l.bmheight - 1),
                (bottom.wrapping_sub(l.bmorgy).wrapping_sub(r) >> 23).max(0),
                (left.wrapping_sub(l.bmorgx).wrapping_sub(r) >> 23).max(0),
                (right.wrapping_sub(l.bmorgx).wrapping_add(r) >> 23).min(l.bmwidth - 1),
            ];
        }
        let need = (l.numsectors * l.numsectors + 7) / 8;
        if l.reject.len() < need {
            let mut pad: Vec<u8> = vec![];
            for v in [4 * l.seclines.len() as u32 + 24, 0, 50, 0x1D4A11] {
                pad.extend(v.to_le_bytes());
            }
            for b in pad {
                if l.reject.len() < need {
                    l.reject.push(b)
                }
            }
            l.reject.resize(need, 0);
        }
        self.l = l;
        self.validcount = 0;
    }
}
