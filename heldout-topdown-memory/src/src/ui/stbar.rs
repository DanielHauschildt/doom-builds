//! The status bar: numbers, keys, arms, the face, the palette, and the cheats (st_stuff).

use super::Event;
use crate::game::*;
use crate::render::screen::{Gfx, Screen};

const ST_Y: i32 = 168;
const ST_NUMPAINFACES: i32 = 5;
const ST_NUMSTRAIGHTFACES: i32 = 3;
const ST_NUMTURNFACES: i32 = 2;
const ST_NUMSPECIALFACES: i32 = 3;
const ST_FACESTRIDE: i32 = ST_NUMSTRAIGHTFACES + ST_NUMTURNFACES + ST_NUMSPECIALFACES;
const ST_TURNOFFSET: i32 = ST_NUMSTRAIGHTFACES;
const ST_OUCHOFFSET: i32 = ST_TURNOFFSET + ST_NUMTURNFACES;
const ST_EVILGRINOFFSET: i32 = ST_OUCHOFFSET + 1;
const ST_RAMPAGEOFFSET: i32 = ST_EVILGRINOFFSET + 1;
const ST_GODFACE: i32 = ST_NUMPAINFACES * ST_FACESTRIDE;
const ST_DEADFACE: i32 = ST_GODFACE + 1;
const ST_EVILGRINCOUNT: i32 = 2 * TICRATE;
const ST_STRAIGHTFACECOUNT: i32 = TICRATE / 2;
const ST_TURNCOUNT: i32 = TICRATE;
const ST_RAMPAGEDELAY: i32 = 2 * TICRATE;
const ST_MUCHPAIN: i32 = 20;

/// A cheat sequence: the typed text, then `params` characters.
struct Cheat {
    slot: &'static str,
    text: Vec<u8>,
    params: usize,
    pos: usize,
    got: Vec<u8>,
}

impl Cheat {
    fn new(slot: &'static str, text: &str, params: usize) -> Cheat {
        Cheat { slot, text: text.to_ascii_lowercase().into_bytes(), params, pos: 0, got: Vec::new() }
    }
    /// cht_CheckCheat: true when the sequence (and its parameters) is complete.
    fn check(&mut self, key: u8) -> bool {
        if self.text.is_empty() {
            return false;
        }
        if self.pos < self.text.len() {
            if self.text[self.pos] == key {
                self.pos += 1;
                self.got.clear();
            } else {
                self.pos = 0;
                return false;
            }
        } else {
            self.got.push(key);
        }
        if self.pos == self.text.len() && self.got.len() == self.params {
            self.pos = 0;
            return true;
        }
        false
    }
}

pub struct StatusBar {
    faceindex: i32,
    facecount: i32,
    priority: i32,
    lastattackdown: i32,
    oldhealth: i32,
    lastcalc: i32,
    st_oldhealth: i32,
    oldweaponsowned: [bool; 9],
    randomnumber: i32,
    keyboxes: [i32; 3],
    cheats: Vec<Cheat>,
    cheats_loaded: bool,
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}

impl StatusBar {
    pub fn new() -> StatusBar {
        StatusBar {
            faceindex: 0,
            facecount: 0,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            lastcalc: 0,
            st_oldhealth: -1,
            oldweaponsowned: [false; 9],
            randomnumber: 0,
            keyboxes: [-1; 3],
            cheats: Vec::new(),
            cheats_loaded: false,
        }
    }

    fn load_cheats(&mut self, game: &Game) {
        let c = |slot: &'static str, params: usize| {
            let text = game.info.cheats.get(slot).cloned().unwrap_or_else(|| slot.to_string());
            Cheat::new(slot, &text, params)
        };
        self.cheats = vec![
            c("idmus", 2),
            c("iddqd", 0),
            c("idkfa", 0),
            c("idfa", 0),
            c("idspispopd", 0),
            c("idclip", 0),
            c("idbeholdv", 0),
            c("idbeholds", 0),
            c("idbeholdi", 0),
            c("idbeholdr", 0),
            c("idbeholda", 0),
            c("idbeholdl", 0),
            c("idbehold", 0),
            c("idchoppers", 0),
            c("idclev", 2),
            c("idmypos", 0),
        ];
        self.cheats_loaded = true;
    }

    /// ST_Start
    pub fn start(&mut self, game: &Game) {
        let p = &game.players[game.consoleplayer];
        self.faceindex = 0;
        self.facecount = 0;
        self.priority = 0;
        self.lastattackdown = -1;
        self.oldhealth = -1;
        self.st_oldhealth = -1;
        self.oldweaponsowned = p.weaponowned;
        self.keyboxes = [-1; 3];
        if !self.cheats_loaded {
            self.load_cheats(game);
        }
    }

    fn calc_pain_offset(&mut self, p: &Player) -> i32 {
        let health = p.health.min(100);
        if health != self.oldhealth {
            self.lastcalc = ST_FACESTRIDE * (((100 - health) * ST_NUMPAINFACES) / 101);
            self.oldhealth = health;
        }
        self.lastcalc
    }

    fn update_face(&mut self, game: &Game) {
        let p = game.players[game.consoleplayer].clone();
        if self.priority < 10 && p.health == 0 {
            self.priority = 9;
            self.faceindex = ST_DEADFACE;
            self.facecount = 1;
        }
        if self.priority < 9 && p.bonuscount != 0 {
            let mut doevilgrin = false;
            for i in 0..9 {
                if self.oldweaponsowned[i] != p.weaponowned[i] {
                    doevilgrin = true;
                    self.oldweaponsowned[i] = p.weaponowned[i];
                }
            }
            if doevilgrin {
                self.priority = 8;
                self.facecount = ST_EVILGRINCOUNT;
                self.faceindex = self.calc_pain_offset(&p) + ST_EVILGRINOFFSET;
            }
        }
        if self.priority < 8 && p.damagecount != 0 && p.attacker.is_some() && p.attacker != p.mo {
            self.priority = 7;
            if p.health - self.st_oldhealth > ST_MUCHPAIN {
                self.facecount = ST_TURNCOUNT;
                self.faceindex = self.calc_pain_offset(&p) + ST_OUCHOFFSET;
            } else if let (Some(mo), Some(att)) = (p.mo, p.attacker) {
                let m = game.mo(mo);
                let a = game.mo(att);
                let badguyangle = point_to_angle2(m.x, m.y, a.x, a.y);
                let (diffang, i);
                if badguyangle > m.angle {
                    diffang = badguyangle.wrapping_sub(m.angle);
                    i = diffang > ANG180;
                } else {
                    diffang = m.angle.wrapping_sub(badguyangle);
                    i = diffang <= ANG180;
                }
                self.facecount = ST_TURNCOUNT;
                self.faceindex = self.calc_pain_offset(&p);
                if diffang < ANG45 {
                    self.faceindex += ST_RAMPAGEOFFSET;
                } else if i {
                    self.faceindex += ST_TURNOFFSET;
                } else {
                    self.faceindex += ST_TURNOFFSET + 1;
                }
            }
        }
        if self.priority < 7 && p.damagecount != 0 {
            if p.health - self.st_oldhealth > ST_MUCHPAIN {
                self.priority = 7;
                self.facecount = ST_TURNCOUNT;
                self.faceindex = self.calc_pain_offset(&p) + ST_OUCHOFFSET;
            } else {
                self.priority = 6;
                self.facecount = ST_TURNCOUNT;
                self.faceindex = self.calc_pain_offset(&p) + ST_RAMPAGEOFFSET;
            }
        }
        if self.priority < 6 {
            if p.attackdown {
                if self.lastattackdown == -1 {
                    self.lastattackdown = ST_RAMPAGEDELAY;
                } else {
                    self.lastattackdown -= 1;
                    if self.lastattackdown == 0 {
                        self.priority = 5;
                        self.faceindex = self.calc_pain_offset(&p) + ST_RAMPAGEOFFSET;
                        self.facecount = 1;
                        self.lastattackdown = 1;
                    }
                }
            } else {
                self.lastattackdown = -1;
            }
        }
        if self.priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
            self.priority = 4;
            self.faceindex = ST_GODFACE;
            self.facecount = 1;
        }
        if self.facecount == 0 {
            self.faceindex = self.calc_pain_offset(&p) + (self.randomnumber % 3);
            self.facecount = ST_STRAIGHTFACECOUNT;
            self.priority = 0;
        }
        self.facecount -= 1;
    }

    /// ST_Ticker
    pub fn ticker(&mut self, game: &mut Game) {
        self.randomnumber = game.rng.m_random();
        let p = &game.players[game.consoleplayer];
        for i in 0..3 {
            self.keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] {
                self.keyboxes[i] = i as i32 + 3;
            }
        }
        self.update_face(game);
        self.st_oldhealth = game.players[game.consoleplayer].health;
    }

    /// ST_doPaletteStuff: which palette (0..13) to show.
    pub fn palette(&self, game: &Game) -> usize {
        let p = &game.players[game.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt {
                cnt = bzc;
            }
        }
        if cnt != 0 {
            let pal = ((cnt + 7) >> 3).min(7);
            (pal + 1) as usize
        } else if p.bonuscount != 0 {
            let pal = ((p.bonuscount + 7) >> 3).min(3);
            (pal + 9) as usize
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        }
    }

    /// ST_Responder: the cheats.
    pub fn responder(&mut self, game: &mut Game, ev: &Event) -> bool {
        let Event::KeyDown(k) = *ev else { return false };
        if !(0..256).contains(&k) {
            return false;
        }
        if !self.cheats_loaded {
            self.load_cheats(game);
        }
        let key = (k as u8).to_ascii_lowercase();
        let mut fired: Vec<(&'static str, Vec<u8>)> = Vec::new();
        for c in self.cheats.iter_mut() {
            if c.check(key) {
                fired.push((c.slot, c.got.clone()));
            }
        }
        let cp = game.consoleplayer;
        let commercial = game.is_commercial();
        for (slot, param) in fired {
            let s = |g: &Game, k: &str| g.info.s(k).to_string();
            let allowed = !game.netgame && game.gameskill != Skill::Nightmare;
            if allowed {
                match slot {
                    "iddqd" => {
                        let p = &mut game.players[cp];
                        p.cheats ^= CF_GODMODE;
                        if p.cheats & CF_GODMODE != 0 {
                            let gm = game.info.misc.god_mode_health;
                            if let Some(mo) = game.players[cp].mo {
                                game.mo_mut(mo).health = gm;
                            }
                            game.players[cp].health = gm;
                            game.players[cp].message = Some(s(game, "STSTR_DQDON"));
                        } else {
                            game.players[cp].message = Some(s(game, "STSTR_DQDOFF"));
                        }
                    }
                    "idfa" | "idkfa" => {
                        let kfa = slot == "idkfa";
                        let (armor, class) = if kfa {
                            (game.info.misc.idkfa_armor, game.info.misc.idkfa_armor_class)
                        } else {
                            (game.info.misc.idfa_armor, game.info.misc.idfa_armor_class)
                        };
                        let p = &mut game.players[cp];
                        p.armorpoints = armor;
                        p.armortype = class;
                        p.weaponowned = [true; 9];
                        for i in 0..4 {
                            p.ammo[i] = p.maxammo[i];
                        }
                        if kfa {
                            p.cards = [true; 6];
                        }
                        let m = s(game, if kfa { "STSTR_KFAADDED" } else { "STSTR_FAADDED" });
                        game.players[cp].message = Some(m);
                    }
                    "idmus" => {
                        let ok = if commercial {
                            let n = (param[0] as i32 - b'0' as i32) * 10 + param[1] as i32 - b'0' as i32;
                            (1..=35).contains(&n)
                        } else {
                            let e = param[0] as i32 - b'1' as i32;
                            let m = param[1] as i32 - b'1' as i32;
                            (0..4).contains(&e) && (0..9).contains(&m)
                        };
                        game.players[cp].message = Some(s(game, if ok { "STSTR_MUS" } else { "STSTR_NOMUS" }));
                    }
                    "idspispopd" | "idclip" => {
                        let ours = if commercial { "idclip" } else { "idspispopd" };
                        if slot == ours {
                            let p = &mut game.players[cp];
                            p.cheats ^= CF_NOCLIP;
                            let on = p.cheats & CF_NOCLIP != 0;
                            game.players[cp].message = Some(s(game, if on { "STSTR_NCON" } else { "STSTR_NCOFF" }));
                        }
                    }
                    "idbeholdv" | "idbeholds" | "idbeholdi" | "idbeholdr" | "idbeholda" | "idbeholdl" => {
                        let i = match slot {
                            "idbeholdv" => PW_INVULNERABILITY,
                            "idbeholds" => PW_STRENGTH,
                            "idbeholdi" => PW_INVISIBILITY,
                            "idbeholdr" => PW_IRONFEET,
                            "idbeholda" => PW_ALLMAP,
                            _ => PW_INFRARED,
                        };
                        if game.players[cp].powers[i] == 0 {
                            game.give_power(cp, i);
                        } else if i != PW_STRENGTH {
                            game.players[cp].powers[i] = 1;
                        } else {
                            game.players[cp].powers[i] = 0;
                        }
                        game.players[cp].message = Some(s(game, "STSTR_BEHOLDX"));
                    }
                    "idbehold" => game.players[cp].message = Some(s(game, "STSTR_BEHOLD")),
                    "idchoppers" => {
                        let p = &mut game.players[cp];
                        p.weaponowned[WP_CHAINSAW] = true;
                        p.powers[PW_INVULNERABILITY] = 1;
                        game.players[cp].message = Some(s(game, "STSTR_CHOPPERS"));
                    }
                    "idmypos" => {
                        if let Some(mo) = game.players[cp].mo {
                            let m = game.mo(mo);
                            let t = format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x as u32, m.y as u32);
                            game.players[cp].message = Some(t);
                        }
                    }
                    _ => {}
                }
            }
            if slot == "idclev" {
                let (epsd, map) = if commercial {
                    (1, (param[0] as i32 - b'0' as i32) * 10 + param[1] as i32 - b'0' as i32)
                } else {
                    (param[0] as i32 - b'0' as i32, param[1] as i32 - b'0' as i32)
                };
                if epsd < 1 || map < 1 {
                    continue;
                }
                let bad = match game.gamemode {
                    GameMode::Retail => epsd > 4 || map > 9,
                    GameMode::Registered => epsd > 3 || map > 9,
                    GameMode::Shareware => epsd > 1 || map > 9,
                    GameMode::Commercial => epsd > 1 || map > 34,
                };
                if bad {
                    continue;
                }
                game.players[cp].message = Some(s(game, "STSTR_CLEV"));
                let sk = game.gameskill;
                game.deferred_init_new(sk, epsd, map);
            }
        }
        false
    }

    fn draw_num(gfx: &Gfx, scr: &mut Screen, x: i32, y: i32, mut num: i32, width: i32, prefix: &str) {
        let Some(zero) = gfx.patch(&format!("{}0", prefix)) else { return };
        let w = zero.width;
        let mut numdigits = width;
        let neg = num < 0;
        if neg {
            if numdigits == 2 && num < -9 {
                num = -9;
            } else if numdigits == 3 && num < -99 {
                num = -99;
            }
            num = -num;
        }
        let mut x = x;
        if num == 0 {
            scr.draw_patch_lo(x - w, y, &zero);
        }
        while num != 0 && numdigits > 0 {
            numdigits -= 1;
            x -= w;
            if let Some(p) = gfx.patch(&format!("{}{}", prefix, num % 10)) {
                scr.draw_patch_lo(x, y, &p);
            }
            num /= 10;
        }
        if neg {
            if let Some(p) = gfx.patch("STTMINUS") {
                scr.draw_patch_lo(x - 8, y, &p);
            }
        }
    }

    fn face_name(i: i32) -> String {
        if i == ST_GODFACE {
            return "STFGOD0".into();
        }
        if i == ST_DEADFACE {
            return "STFDEAD0".into();
        }
        let pain = i / ST_FACESTRIDE;
        let k = i % ST_FACESTRIDE;
        match k {
            0..=2 => format!("STFST{}{}", pain, k),
            3 => format!("STFTR{}0", pain),
            4 => format!("STFTL{}0", pain),
            5 => format!("STFOUCH{}", pain),
            6 => format!("STFEVL{}", pain),
            _ => format!("STFKILL{}", pain),
        }
    }

    /// Draws the complete status bar (rows 168..200 of the 320 x 200 screen).
    pub fn drawer(&mut self, game: &Game, gfx: &Gfx, scr: &mut Screen) {
        let p = &game.players[game.consoleplayer];
        if let Some(bar) = gfx.patch("STBAR") {
            scr.draw_patch_lo(0, ST_Y, &bar);
        }
        let deathmatch = game.deathmatch != 0;
        if !deathmatch {
            if let Some(arms) = gfx.patch("STARMS") {
                scr.draw_patch_lo(104, ST_Y, &arms);
            }
        }
        if game.netgame {
            if let Some(fb) = gfx.patch(&format!("STFB{}", game.consoleplayer)) {
                scr.draw_patch_lo(143, ST_Y, &fb);
            }
        }
        // ready ammo
        let am = game.info.weapons.get(p.readyweapon).map(|w| w.ammo).unwrap_or(AM_NOAMMO);
        if am < 4 {
            Self::draw_num(gfx, scr, 44, 171, p.ammo[am], 3, "STTNUM");
        }
        // health and armor
        Self::draw_num(gfx, scr, 90, 171, p.health, 3, "STTNUM");
        Self::draw_num(gfx, scr, 221, 171, p.armorpoints, 3, "STTNUM");
        if let Some(pc) = gfx.patch("STTPRCNT") {
            scr.draw_patch_lo(90, 171, &pc);
            scr.draw_patch_lo(221, 171, &pc);
        }
        if !deathmatch {
            for i in 0..6 {
                let owned = p.weaponowned[i + 1];
                let name = if owned { format!("STYSNUM{}", i + 2) } else { format!("STGNUM{}", i + 2) };
                if let Some(pt) = gfx.patch(&name) {
                    scr.draw_patch_lo(111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10, &pt);
                }
            }
        } else {
            let mut frags = 0;
            for i in 0..MAXPLAYERS {
                if i != game.consoleplayer {
                    frags += p.frags[i];
                } else {
                    frags -= p.frags[i];
                }
            }
            Self::draw_num(gfx, scr, 138, 171, frags, 2, "STTNUM");
        }
        if let Some(face) = gfx.patch(&Self::face_name(self.faceindex)) {
            scr.draw_patch_lo(143, ST_Y, &face);
        }
        // keys
        let mut keyboxes = [-1i32; 3];
        for i in 0..3 {
            keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] {
                keyboxes[i] = i as i32 + 3;
            }
        }
        let _ = self.keyboxes;
        for (i, &kb) in keyboxes.iter().enumerate() {
            if kb >= 0 {
                if let Some(k) = gfx.patch(&format!("STKEYS{}", kb)) {
                    scr.draw_patch_lo(239, 171 + 10 * i as i32, &k);
                }
            }
        }
        // ammo counts: clip, shell, cell, missile rows
        let ys = [173, 179, 191, 185];
        for i in 0..4 {
            Self::draw_num(gfx, scr, 288, ys[i], p.ammo[i], 3, "STYSNUM");
            Self::draw_num(gfx, scr, 314, ys[i], p.maxammo[i], 3, "STYSNUM");
        }
    }
}
