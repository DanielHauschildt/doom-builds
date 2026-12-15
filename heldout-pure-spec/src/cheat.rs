//! Cheats (spec chapter 01 section 9).
use crate::game::*;
use crate::tables::*;

#[derive(Clone, Default)]
pub struct Seq { code: Vec<u8>, params: usize, orig: usize, pos: usize, got: Vec<u8> }

impl Seq {
    fn new(s: &str, params: usize) -> Seq {
        Seq { code: s.as_bytes().to_vec(), params, orig: s.len(), pos: 0, got: Vec::new() }
    }
    fn key(&mut self, k: u8) -> bool {
        if self.params > 0 && self.code.len() < self.orig {
            return false;
        }
        if self.pos < self.code.len() {
            if k == self.code[self.pos] {
                self.pos += 1;
            } else {
                self.pos = 0;
            }
            self.got.clear();
        } else if self.got.len() < self.params {
            self.got.push(k);
        }
        if self.pos >= self.code.len() && self.got.len() >= self.params {
            self.pos = 0;
            return true;
        }
        false
    }
}

#[derive(Clone)]
pub struct Cheats {
    /// `-nocheats`: codes of the patch are ignored
    pub locked: bool,
    pub mus: Seq,
    choppers: Seq,
    god: Seq,
    ammokeys: Seq,
    ammo: Seq,
    noclip1: Seq,
    noclip2: Seq,
    powers: [Seq; 6],
    behold: Seq,
    clev: Seq,
    mypos: Seq,
    pub amap: Seq,
}

impl Default for Cheats {
    fn default() -> Cheats {
        let s = |c: &str| Seq::new(c, 0);
        Cheats {
            locked: false,
            mus: Seq::new("idmus", 2),
            choppers: s("idchoppers"),
            god: s("iddqd"),
            ammokeys: s("idkfa"),
            ammo: s("idfa"),
            noclip1: s("idspispopd"),
            noclip2: s("idclip"),
            powers: [s("idbeholdv"), s("idbeholds"), s("idbeholdi"), s("idbeholdr"), s("idbeholda"), s("idbeholdl")],
            behold: s("idbehold"),
            clev: Seq::new("idclev", 2),
            mypos: s("idmypos"),
            amap: s("iddt"),
        }
    }
}

impl Cheats {
    pub fn patch(&mut self, name: &str, value: &[u8]) {
        let q = match name.to_ascii_lowercase().as_str() {
            "change music" => &mut self.mus,
            "chainsaw" => &mut self.choppers,
            "god mode" => &mut self.god,
            "ammo & keys" => &mut self.ammokeys,
            "ammo" => &mut self.ammo,
            "no clipping 1" => &mut self.noclip1,
            "no clipping 2" => &mut self.noclip2,
            "invincibility" => &mut self.powers[0],
            "berserk" => &mut self.powers[1],
            "invisibility" => &mut self.powers[2],
            "radiation suit" => &mut self.powers[3],
            "auto-map" => &mut self.powers[4],
            "lite-amp goggles" => &mut self.powers[5],
            "behold menu" => &mut self.behold,
            "level warp" => &mut self.clev,
            "player position" => &mut self.mypos,
            "map cheat" => &mut self.amap,
            _ => return,
        };
        let n = value.iter().position(|&c| c == 255).unwrap_or(value.len()).min(q.orig);
        q.code = value[..n].to_vec();
    }
    pub fn amap_key(&mut self, k: u8) -> bool {
        self.amap.key(k)
    }
}

impl Game {
    /// Offers a key that went down to the cheats.
    pub fn cheat_key(&mut self, k: u8) {
        if self.netgame {
            return;
        }
        let p = self.consoleplayer;
        let body = match self.players[p].mo {
            Some(m) => m,
            None => return,
        };
        if self.skill != 4 {
            let com = self.commercial();
            if self.cheats.god.key(k) {
                self.players[p].cheats ^= CF_GODMODE;
                if self.players[p].cheats & CF_GODMODE != 0 {
                    self.mm(body).health = 100;
                    self.players[p].health = 100;
                    self.msg(p, "cheat god mode on");
                } else {
                    self.msg(p, "cheat god mode off");
                }
            } else if self.cheats.ammo.key(k) {
                self.give_all(p, false);
                self.msg(p, "cheat weapons");
            } else if self.cheats.ammokeys.key(k) {
                self.give_all(p, true);
                self.msg(p, "cheat weapons and keys");
            } else if self.cheats.mus.key(k) {
                self.msg(p, "cheat music");
                let (a, b) = (self.cheats.mus.got[0] as i32 - 48, self.cheats.mus.got[1] as i32 - 48);
                let (n, max, base) = if com || self.version < VULT {
                    (10 * a + b, 35, MUS_RUNNIN - 1)
                } else {
                    ((a - 1) * 9 + b - 1, 31, MUS_E1M1)
                };
                if n > max && (max != 35 || self.version >= V18) {
                    self.msg(p, "cheat no such music");
                } else {
                    if base + n < 1 {
                        crate::fatal(&format!("Bad music number {}", base + n));
                    }
                    self.start_music(base + n, true);
                }
            } else if if com { self.cheats.noclip2.key(k) } else { self.cheats.noclip1.key(k) } {
                self.players[p].cheats ^= CF_NOCLIP;
                let on = self.players[p].cheats & CF_NOCLIP != 0;
                self.msg(p, if on { "cheat no clipping on" } else { "cheat no clipping off" });
            }
            for (i, pw) in [PW_INVUL, PW_STRENGTH, PW_INVIS, PW_IRONFEET, PW_ALLMAP, PW_INFRARED].into_iter().enumerate() {
                if self.cheats.powers[i].key(k) {
                    if self.players[p].powers[pw] == 0 {
                        self.give_power(p, pw);
                    } else {
                        self.players[p].powers[pw] = if pw == PW_STRENGTH { 0 } else { 1 };
                    }
                    self.msg(p, "cheat power-up toggled");
                }
            }
            if self.cheats.behold.key(k) {
                self.msg(p, "cheat power-up list");
            } else if self.cheats.choppers.key(k) {
                self.players[p].weaponowned[WP_CHAINSAW] = true;
                self.players[p].powers[PW_INVUL] = 1;
                self.msg(p, "cheat chainsaw");
            } else if self.cheats.mypos.key(k) {
                let m = self.m(body);
                let v = [m.angle, m.x as u32, m.y as u32];
                let mut t = self.txt("cheat position");
                for n in v {
                    t = t.replacen("%x", &format!("{:x}", n), 1);
                }
                self.players[p].message = Some(t);
            }
        }
        if self.cheats.clev.key(k) {
            let (a, b) = (self.cheats.clev.got[0] as i32 - 48, self.cheats.clev.got[1] as i32 - 48);
            let (ep, map, ok) = if self.commercial() {
                let n = a * 10 + b;
                (0, n, (1..=40).contains(&n))
            } else {
                let last = if self.version >= VULT { 4 } else { 3 };
                (a, b, (1..=last).contains(&a) && (1..=9).contains(&b))
            };
            if ok {
                self.msg(p, "cheat changing level");
                let s = self.skill;
                self.defered_init_new(s, ep, map);
            }
        }
    }

    fn give_all(&mut self, p: usize, keys: bool) {
        let pl = &mut self.players[p];
        pl.armorpoints = 200;
        pl.armortype = 2;
        pl.weaponowned = [true; 9];
        pl.ammo = pl.maxammo;
        if keys {
            pl.cards = [true; 6];
        }
    }
}
