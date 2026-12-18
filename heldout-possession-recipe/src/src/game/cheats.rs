//! Cheats (chapter 01 §9, chapter 15 §5).
use super::*;

#[derive(Clone, Default, Debug)]
pub struct CheatSeq { pub seq: Vec<u8>, pub params: usize, pub pos: usize, pub args: Vec<u8>, pub broken: bool }

impl CheatSeq {
    pub fn new(seq: &[u8], params: usize, original_len: usize) -> CheatSeq {
        CheatSeq { seq: seq.to_vec(), params, pos: 0, args: Vec::new(), broken: params > 0 && seq.len() < original_len }
    }
    /// Offers a key. True when the whole cheat was typed.
    pub fn check(&mut self, key: u8) -> bool {
        if self.broken { return false; }
        if self.pos < self.seq.len() {
            if key == self.seq[self.pos] { self.pos += 1; } else { self.pos = 0; self.args.clear(); }
        } else {
            self.args.push(key);
            self.pos += 1;
        }
        if self.pos == self.seq.len() + self.params {
            self.pos = 0;
            if self.params > 0 && self.args.len() < self.params { return false; }
            return true;
        }
        false
    }
}

#[derive(Clone, Default, Debug)]
pub struct CheatState {
    pub god: CheatSeq,
    pub ammonokey: CheatSeq,
    pub ammo: CheatSeq,
    pub mus: CheatSeq,
    pub noclip: CheatSeq,
    pub noclip2: CheatSeq,
    pub powerup: [CheatSeq; 7],
    pub choppers: CheatSeq,
    pub mypos: CheatSeq,
    pub clev: CheatSeq,
    pub iddt: CheatSeq,
    pub init: bool,
}

impl Game {
    pub fn init_cheats(&mut self) {
        let c = |g: &Game, name: &str, orig: &str, params: usize| CheatSeq::new(g.info.cheat(name), params, orig.len());
        let s = CheatState {
            god: c(self, "God mode", "iddqd", 0),
            ammonokey: c(self, "Ammo", "idfa", 0),
            ammo: c(self, "Ammo & Keys", "idkfa", 0),
            mus: c(self, "Change music", "idmus", 2),
            noclip: c(self, "No Clipping 1", "idspispopd", 0),
            noclip2: c(self, "No Clipping 2", "idclip", 0),
            powerup: [
                c(self, "Invincibility", "idbeholdv", 0), c(self, "Berserk", "idbeholds", 0), c(self, "Invisibility", "idbeholdi", 0),
                c(self, "Radiation Suit", "idbeholdr", 0), c(self, "Auto-map", "idbeholda", 0), c(self, "Lite-Amp Goggles", "idbeholdl", 0),
                c(self, "BEHOLD menu", "idbehold", 0),
            ],
            choppers: c(self, "Chainsaw", "idchoppers", 0),
            mypos: c(self, "Player Position", "idmypos", 0),
            clev: c(self, "Level Warp", "idclev", 2),
            iddt: c(self, "Map cheat", "iddt", 0),
            init: true,
        };
        self.cheat_state = s;
    }

    /// A key went down during a level (chapter 01 §9). `key` is the character without shift.
    pub fn cheat_responder(&mut self, key: u8) {
        if !self.cheat_state.init { self.init_cheats(); }
        let key = key.to_ascii_lowercase();
        let cp = self.consoleplayer;
        if !self.netgame && self.skill != 4 {
            let cs = &mut self.cheat_state;
            if cs.god.check(key) {
                let p = &mut self.players[cp];
                p.cheats ^= CF_GODMODE;
                let msg;
                if p.cheats & CF_GODMODE != 0 {
                    if let Some(mo) = p.mo { self.level.mobjs[mo].health = 100; }
                    self.players[cp].health = 100;
                    msg = "cheat god mode on";
                } else { msg = "cheat god mode off"; }
                let t = self.info.text(msg).to_string();
                self.set_message(cp, &t);
            } else if cs.ammonokey.check(key) {
                self.give_all(cp, false);
                let t = self.info.text("cheat weapons").to_string();
                self.set_message(cp, &t);
            } else if cs.ammo.check(key) {
                self.give_all(cp, true);
                let t = self.info.text("cheat weapons and keys").to_string();
                self.set_message(cp, &t);
            } else if cs.mus.check(key) {
                let a = cs.mus.args[0] as i32 - b'0' as i32;
                let b = cs.mus.args[1] as i32 - b'0' as i32;
                cs.mus.args.clear();
                self.cheat_music(a, b);
            } else if (self.gamemode != GameMode::Commercial && cs.noclip.check(key)) || (self.gamemode == GameMode::Commercial && cs.noclip2.check(key)) {
                self.players[cp].cheats ^= CF_NOCLIP;
                let t = if self.players[cp].cheats & CF_NOCLIP != 0 { "cheat no clipping on" } else { "cheat no clipping off" };
                let t = self.info.text(t).to_string();
                self.set_message(cp, &t);
            }
            for i in 0..6 {
                if self.cheat_state.powerup[i].check(key) {
                    if self.players[cp].powers[i] == 0 { self.give_power(cp, i); }
                    else if i != PW_STRENGTH { self.players[cp].powers[i] = 1; }
                    else { self.players[cp].powers[i] = 0; }
                    let t = self.info.text("cheat power-up toggled").to_string();
                    self.set_message(cp, &t);
                }
            }
            let cs = &mut self.cheat_state;
            if cs.powerup[6].check(key) {
                let t = self.info.text("cheat power-up list").to_string();
                self.set_message(cp, &t);
            } else if cs.choppers.check(key) {
                self.players[cp].weaponowned[WP_CHAINSAW] = true;
                self.players[cp].powers[PW_INVULNERABILITY] = 1;
                let t = self.info.text("cheat chainsaw").to_string();
                self.set_message(cp, &t);
            } else if cs.mypos.check(key) {
                let (a, x, y) = match self.players[cp].mo { Some(m) => { let m = &self.level.mobjs[m]; (m.angle, m.x as u32, m.y as u32) } None => (0, 0, 0) };
                let t = self.info.text("cheat position").to_string();
                let t = t.replacen("%x", &format!("{:x}", a), 1).replacen("%x", &format!("{:x}", x), 1).replacen("%x", &format!("{:x}", y), 1);
                self.set_message(cp, &t);
            }
        }
        if !self.netgame && self.cheat_state.clev.check(key) {
            let a = self.cheat_state.clev.args[0] as i32 - b'0' as i32;
            let b = self.cheat_state.clev.args[1] as i32 - b'0' as i32;
            self.cheat_state.clev.args.clear();
            let (epsd, map) = if self.gamemode == GameMode::Commercial { (1, a * 10 + b) } else { (a, b) };
            let ok = if self.gamemode == GameMode::Commercial { (1..=40).contains(&map) } else {
                let maxep = if self.version >= Version::Ultimate { 4 } else { 3 };
                (1..=maxep).contains(&epsd) && (1..=9).contains(&map)
                    && !(self.gamemode == GameMode::Shareware && epsd > 1)
                    && !(self.gamemode == GameMode::Registered && epsd > 3)
            };
            if ok {
                let t = self.info.text("cheat changing level").to_string();
                self.set_message(cp, &t);
                self.defered_init_new(self.skill, epsd, map);
            }
        }
    }

    fn give_all(&mut self, cp: usize, keys: bool) {
        let p = &mut self.players[cp];
        p.armorpoints = 200;
        p.armortype = 2;
        p.weaponowned = [true; 9];
        for i in 0..4 { p.ammo[i] = p.maxammo[i]; }
        if keys { p.cards = [true; 6]; }
    }

    fn cheat_music(&mut self, a: i32, b: i32) {
        let cp = self.consoleplayer;
        let idx: i32;
        if self.gamemode == GameMode::Commercial || self.version < Version::Ultimate {
            let n = a * 10 + b;
            if n > 35 { let t = self.info.text("cheat no such music").to_string(); self.set_message(cp, &t); return; }
            idx = crate::sound::music_num("runnin") as i32 + n - 1;
        } else {
            let n = 9 * (a - 1) + (b - 1);
            if n > 31 { let t = self.info.text("cheat no such music").to_string(); self.set_message(cp, &t); return; }
            idx = crate::sound::music_num("e1m1") as i32 + n;
        }
        let t = self.info.text("cheat music").to_string();
        self.set_message(cp, &t);
        if idx < 1 { crate::fatal("Bad music number"); }
        crate::sound::change_music(self, idx as usize, true);
    }

    /// iddt on the automap (chapter 10 §3). True when complete.
    pub fn check_iddt(&mut self, key: u8) -> bool {
        if !self.cheat_state.init { self.init_cheats(); }
        if self.deathmatch != 0 { return false; }
        self.cheat_state.iddt.check(key.to_ascii_lowercase())
    }
}
