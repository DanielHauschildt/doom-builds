//! Cheats (chapter 01 §9, chapter 15 §5).
use super::data::{mus, sfx, MUSIC_NAMES};
use super::defs::*;
use super::Game;

/// One cheat sequence.
#[derive(Clone, Debug, Default)]
pub struct Cheat {
    pub seq: Vec<u8>,
    /// length of the original code
    pub orig_len: usize,
    pub params: usize,
}

impl Cheat {
    fn new(s: &str, params: usize) -> Cheat {
        Cheat { seq: s.as_bytes().to_vec(), orig_len: s.len(), params }
    }
}

/// The key sequences (changeable by a patch).
#[derive(Clone, Debug, Default)]
pub struct CheatCodes {
    pub doom2: bool,
    pub mus: Cheat,
    pub choppers: Cheat,
    pub god: Cheat,
    pub ammo: Cheat,
    pub ammonokey: Cheat,
    pub noclip1: Cheat,
    pub noclip2: Cheat,
    pub powerup: [Cheat; 6],
    pub behold: Cheat,
    pub clev: Cheat,
    pub mypos: Cheat,
    pub amap: Cheat,
}

impl CheatCodes {
    pub fn new(doom2: bool) -> CheatCodes {
        CheatCodes {
            doom2,
            mus: Cheat::new("idmus", 2),
            choppers: Cheat::new("idchoppers", 0),
            god: Cheat::new("iddqd", 0),
            ammo: Cheat::new("idkfa", 0),
            ammonokey: Cheat::new("idfa", 0),
            noclip1: Cheat::new("idspispopd", 0),
            noclip2: Cheat::new("idclip", 0),
            powerup: [
                Cheat::new("idbeholdv", 0),
                Cheat::new("idbeholds", 0),
                Cheat::new("idbeholdi", 0),
                Cheat::new("idbeholdr", 0),
                Cheat::new("idbeholda", 0),
                Cheat::new("idbeholdl", 0),
            ],
            behold: Cheat::new("idbehold", 0),
            clev: Cheat::new("idclev", 2),
            mypos: Cheat::new("idmypos", 0),
            amap: Cheat::new("iddt", 0),
        }
    }

    /// A patch changes a code (chapter 15 §5). Returns false for unknown names.
    pub fn set(&mut self, name: &str, value: &[u8]) -> bool {
        let c = match name.to_ascii_lowercase().as_str() {
            "change music" => &mut self.mus,
            "chainsaw" => &mut self.choppers,
            "god mode" => &mut self.god,
            "ammo & keys" => &mut self.ammo,
            "ammo" => &mut self.ammonokey,
            "no clipping 1" => &mut self.noclip1,
            "no clipping 2" => &mut self.noclip2,
            "invincibility" => &mut self.powerup[0],
            "berserk" => &mut self.powerup[1],
            "invisibility" => &mut self.powerup[2],
            "radiation suit" => &mut self.powerup[3],
            "auto-map" => &mut self.powerup[4],
            "lite-amp goggles" => &mut self.powerup[5],
            "behold menu" => &mut self.behold,
            "level warp" => &mut self.clev,
            "player position" => &mut self.mypos,
            "map cheat" => &mut self.amap,
            _ => return false,
        };
        let mut v: Vec<u8> = value.iter().copied().take_while(|&b| b != 255).collect();
        v.truncate(c.orig_len);
        c.seq = v;
        true
    }
}

/// Progress of one cheat.
#[derive(Clone, Copy, Debug, Default)]
pub struct CheatProgress {
    pub chars_read: usize,
    pub param_read: usize,
    pub params: [u8; 2],
}

/// Progress of all cheats.
#[derive(Clone, Debug, Default)]
pub struct CheatState {
    pub mus: CheatProgress,
    pub choppers: CheatProgress,
    pub god: CheatProgress,
    pub ammo: CheatProgress,
    pub ammonokey: CheatProgress,
    pub noclip: CheatProgress,
    pub powerup: [CheatProgress; 6],
    pub behold: CheatProgress,
    pub clev: CheatProgress,
    pub mypos: CheatProgress,
    pub amap: CheatProgress,
}

/// Recognition of chapter 01 §9.1.
pub fn check_cheat(c: &Cheat, p: &mut CheatProgress, key: u8) -> bool {
    if c.params > 0 && c.seq.len() < c.orig_len {
        return false;
    }
    if p.chars_read < c.seq.len() {
        if key == c.seq[p.chars_read] {
            p.chars_read += 1;
        } else {
            p.chars_read = 0;
        }
        p.param_read = 0;
    } else if p.param_read < c.params {
        p.params[p.param_read] = key;
        p.param_read += 1;
    }
    if p.chars_read >= c.seq.len() && p.param_read >= c.params {
        p.chars_read = 0;
        p.param_read = 0;
        return true;
    }
    false
}

impl Game {
    /// A key (character, without shift) offered to the cheats of chapter 01 §9.
    pub fn cheat_key(&mut self, key: u8) {
        if self.netgame {
            return;
        }
        let cp = self.consoleplayer;
        let codes = &self.cheat_codes;
        let st = &mut self.cheat_state;
        if self.gameskill != 4 {
            if check_cheat(&codes.god, &mut st.god, key) {
                let p = &mut self.players[cp];
                p.cheats ^= CF_GODMODE;
                if p.cheats & CF_GODMODE != 0 {
                    if let Some(mo) = p.mo {
                        self.mobjs[mo].health = 100;
                    }
                    self.players[cp].health = 100;
                    self.players[cp].message = Some(self.text("STSTR_DQDON"));
                } else {
                    self.players[cp].message = Some(self.text("STSTR_DQDOFF"));
                }
            } else if check_cheat(&codes.ammonokey, &mut st.ammonokey, key) {
                self.cheat_give_all(false);
                self.players[cp].message = Some(self.text("STSTR_FAADDED"));
            } else if check_cheat(&codes.ammo, &mut st.ammo, key) {
                self.cheat_give_all(true);
                self.players[cp].message = Some(self.text("STSTR_KFAADDED"));
            } else if check_cheat(&codes.mus, &mut st.mus, key) {
                let buf = st.mus.params;
                self.cheat_music(buf);
            } else if {
                let c = if codes.doom2 { &codes.noclip2 } else { &codes.noclip1 };
                check_cheat(c, &mut st.noclip, key)
            } {
                let p = &mut self.players[cp];
                p.cheats ^= CF_NOCLIP;
                let m = if p.cheats & CF_NOCLIP != 0 { "STSTR_NCON" } else { "STSTR_NCOFF" };
                self.players[cp].message = Some(self.text(m));
            }
            let codes = &self.cheat_codes;
            let st = &mut self.cheat_state;
            let mut hits = [false; 6];
            for i in 0..6 {
                hits[i] = check_cheat(&codes.powerup[i], &mut st.powerup[i], key);
            }
            for i in 0..6 {
                if hits[i] {
                    if self.players[cp].powers[i] == 0 {
                        self.give_power(cp, i);
                    } else if i != PW_STRENGTH {
                        self.players[cp].powers[i] = 1;
                    } else {
                        self.players[cp].powers[i] = 0;
                    }
                    self.players[cp].message = Some(self.text("STSTR_BEHOLDX"));
                }
            }
            let codes = &self.cheat_codes;
            let st = &mut self.cheat_state;
            if check_cheat(&codes.behold, &mut st.behold, key) {
                self.players[cp].message = Some(self.text("STSTR_BEHOLD"));
            } else if check_cheat(&codes.choppers, &mut st.choppers, key) {
                self.players[cp].weaponowned[WP_CHAINSAW] = true;
                self.players[cp].powers[PW_INVULNERABILITY] = 1;
                self.players[cp].message = Some(self.text("STSTR_CHOPPERS"));
            } else if check_cheat(&codes.mypos, &mut st.mypos, key) {
                if let Some(mo) = self.players[cp].mo {
                    let m = &self.mobjs[mo];
                    self.players[cp].message =
                        Some(format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x as u32, m.y as u32));
                }
            }
        }
        let codes = &self.cheat_codes;
        let st = &mut self.cheat_state;
        if check_cheat(&codes.clev, &mut st.clev, key) {
            let buf = st.clev.params;
            let a = buf[0] as i32 - b'0' as i32;
            let b = buf[1] as i32 - b'0' as i32;
            let (epsd, map) = if self.gamemode == GameMode::Commercial { (1, a * 10 + b) } else { (a, b) };
            if self.gamemode == GameMode::Commercial {
                if !(1..=40).contains(&map) {
                    return;
                }
            } else {
                let maxep = if self.gamemode == GameMode::Retail { 4 } else { 3 };
                if !(1..=maxep).contains(&epsd) || !(1..=9).contains(&map) {
                    return;
                }
            }
            self.players[cp].message = Some(self.text("STSTR_CLEV"));
            let skill = self.gameskill;
            self.defered_init_new(skill, epsd, map);
        }
    }

    fn cheat_give_all(&mut self, keys: bool) {
        let p = &mut self.players[self.consoleplayer];
        p.armorpoints = 200;
        p.armortype = 2;
        for w in p.weaponowned.iter_mut() {
            *w = true;
        }
        for i in 0..NUMAMMO {
            p.ammo[i] = p.maxammo[i];
        }
        if keys {
            p.cards = [true; NUMCARDS];
        }
    }

    fn cheat_music(&mut self, buf: [u8; 2]) {
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.text("STSTR_MUS"));
        let a = buf[0] as i32 - b'0' as i32;
        let b = buf[1] as i32 - b'0' as i32;
        let (n, base, limit) = if self.gamemode == GameMode::Commercial || self.gamemode != GameMode::Retail {
            (a * 10 + b, mus::RUNNIN as i32 - 1, 35)
        } else {
            (9 * (a - 1) + (b - 1), mus::E1M1 as i32, 31)
        };
        if n > limit {
            self.players[cp].message = Some(self.text("STSTR_NOMUS"));
            return;
        }
        let idx = base + n;
        if idx < 1 || idx as usize >= MUSIC_NAMES.len() {
            super::mobj::fatal_error(format!("Bad music number {}", idx));
        }
        self.change_music(idx as usize, true);
        let _ = sfx::NONE;
    }
}
