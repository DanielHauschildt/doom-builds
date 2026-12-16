//! Chapter 01 §9: cheats.
use crate::sound::Src;
use crate::tables::*;
use crate::*;

pub const NUM: usize = 17;
/// Names in a patch (chapter 15 §5), original codes, following keys.
pub const CODES: [(&str, &str, usize); NUM] = [
    ("Change music", "idmus", 2), ("Chainsaw", "idchoppers", 0), ("God mode", "iddqd", 0), ("Ammo & Keys", "idkfa", 0), ("Ammo", "idfa", 0),
    ("No Clipping 1", "idspispopd", 0), ("No Clipping 2", "idclip", 0), ("Invincibility", "idbeholdv", 0), ("Berserk", "idbeholds", 0),
    ("Invisibility", "idbeholdi", 0), ("Radiation Suit", "idbeholdr", 0), ("Auto-map", "idbeholda", 0), ("Lite-Amp Goggles", "idbeholdl", 0),
    ("BEHOLD menu", "idbehold", 0), ("Level Warp", "idclev", 2), ("Player Position", "idmypos", 0), ("Map cheat", "iddt", 0),
];
const MUS: usize = 0;
const CHOPPERS: usize = 1;
const GOD: usize = 2;
const KFA: usize = 3;
const FA: usize = 4;
const CLIP1: usize = 5;
const BEHOLD: usize = 13;
const CLEV: usize = 14;
const POS: usize = 15;
pub const IDDT: usize = 16;

#[derive(Default, Clone, Copy)]
pub struct Progress { read: usize, params: usize, p: [u8; 2] }
#[derive(Default)]
pub struct Cheats { p: [Progress; NUM] }

impl Game {
    /// §9.1
    pub fn cheat_key(&mut self, c: usize, key: i32) -> bool {
        let seq = &self.cheatcodes[c];
        let (_, orig, params) = CODES[c];
        if params > 0 && seq.len() < orig.len() {
            return false;
        }
        let p = &mut self.cheat.p[c];
        if p.read < seq.len() {
            p.read = if key == seq[p.read] as i32 { p.read + 1 } else { 0 };
            p.params = 0;
        } else if p.params < params {
            p.p[p.params] = key as u8;
            p.params += 1;
        }
        if p.read >= seq.len() && p.params >= params {
            p.read = 0;
            p.params = 0;
            return true;
        }
        false
    }
    fn cheat_digits(&self, c: usize) -> (i32, i32) {
        let p = self.cheat.p[c].p;
        (p[0] as i32 - 48, p[1] as i32 - 48)
    }
    fn weapons_cheat(&mut self, i: usize) {
        let p = &mut self.players[i];
        p.armor = 200;
        p.armortype = 2;
        p.owned = [true; 9];
        p.ammo = p.maxammo;
    }
    pub fn cheat_responder(&mut self, key: i32) {
        if self.netgame {
            return;
        }
        let i = self.localplayer;
        if self.skill != 4 {
            self.main_cheats(i, key);
        }
        if self.cheat_key(CLEV, key) {
            let (a, b) = self.cheat_digits(CLEV);
            let (mut e, mut m) = if self.doom2() { (1, a * 10 + b) } else { (a, b) };
            if self.version == Version::Chex {
                e = e.min(1);
                m = m.min(5);
            }
            let top = if self.version >= Version::Ultimate { 4 } else { 3 };
            let ok = if self.doom2() { (1..=40).contains(&m) } else { (1..=top).contains(&e) && (1..=9).contains(&m) };
            if ok {
                self.say(i, "cheat changing level");
                self.new_game = (self.skill, e, m);
                self.pending = Pending::NewGame;
            }
        }
    }
    fn main_cheats(&mut self, i: usize, key: i32) {
        let clip = CLIP1 + self.doom2() as usize;
        if self.cheat_key(GOD, key) {
            self.players[i].cheats ^= CF_GOD;
            if self.players[i].cheats & CF_GOD != 0 {
                let m = self.players[i].mo;
                if self.obj.valid(m) {
                    self.obj[m].health = 100;
                }
                self.players[i].health = 100;
                self.say(i, "cheat god mode on");
            } else {
                self.say(i, "cheat god mode off");
            }
        } else if self.cheat_key(FA, key) {
            self.weapons_cheat(i);
            self.say(i, "cheat weapons");
        } else if self.cheat_key(KFA, key) {
            self.weapons_cheat(i);
            self.players[i].keys = [true; 6];
            self.say(i, "cheat weapons and keys");
        } else if self.cheat_key(MUS, key) {
            let (a, b) = self.cheat_digits(MUS);
            let (n, first, top) = if self.doom2() || self.version < Version::Ultimate { (a * 10 + b, MUS_RUNNIN - 1, 35) } else { ((a - 1) * 9 + b - 1, MUS_E1M1, 31) };
            self.say(i, "cheat music");
            if n > top && self.version >= Version::V18 {
                self.say(i, "cheat no such music");
            } else {
                self.music(first + n, true);
            }
        } else if self.cheat_key(clip, key) {
            self.players[i].cheats ^= CF_NOCLIP;
            let on = self.players[i].cheats & CF_NOCLIP != 0;
            self.say(i, if on { "cheat no clipping on" } else { "cheat no clipping off" });
        }
        for k in 0..6 {
            if self.cheat_key(7 + k, key) {
                if self.players[i].powers[k] == 0 {
                    self.give_power(i, k);
                } else {
                    self.players[i].powers[k] = (k != PW_STRENGTH) as i32;
                }
                self.say(i, "cheat power-up toggled");
            }
        }
        if self.cheat_key(BEHOLD, key) {
            self.say(i, "cheat power-up list");
        } else if self.cheat_key(CHOPPERS, key) {
            self.players[i].owned[7] = true;
            self.players[i].powers[PW_INVULN] = 1;
            self.say(i, "cheat chainsaw");
        } else if self.cheat_key(POS, key) {
            let (a, x, y) = self.local_body().map_or((0, 0, 0), |o| (o.angle, o.x, o.y));
            let mut t = self.text("cheat position");
            for v in [a, x as u32, y as u32] {
                t = t.replacen("%x", &format!("{v:x}"), 1);
            }
            self.players[i].message = Some(t);
        }
    }
    #[allow(dead_code)]
    pub(crate) fn beep(&mut self, s: i32) { self.sound(Src::None, s); }
}
