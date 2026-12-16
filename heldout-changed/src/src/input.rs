//! Keys, commands and cheats (chapter 01 §2, §9)
use crate::game::*;

pub const K_TAB: u8 = 9;
pub const K_ENTER: u8 = 13;
pub const K_ESC: u8 = 27;
pub const K_BACKSPACE: u8 = 127;
pub const K_LEFT: u8 = 0xac;
pub const K_UP: u8 = 0xad;
pub const K_RIGHT: u8 = 0xae;
pub const K_DOWN: u8 = 0xaf;
pub const K_SHIFT: u8 = 0xb6;
pub const K_CTRL: u8 = 0x9d;
pub const K_ALT: u8 = 0xb8;
pub const K_F1: u8 = 0xbb;
pub const K_F11: u8 = 0xd7;
pub const K_F12: u8 = 0xd8;
pub const K_PAUSE: u8 = 0xff;

pub struct Input {
    pub events: std::collections::VecDeque<(u8, bool)>,
    held: [bool; 256],
    turnheld: i32,
    carry: i16,
    pause: bool,
    pub save: Option<i32>,
    /// progress of each cheat, keys typed as parameters
    cheat: [(usize, Vec<u8>); 17],
}
impl Input {
    pub fn new() -> Input {
        Input {
            events: Default::default(),
            held: [false; 256],
            turnheld: 0,
            carry: 0,
            pause: false,
            save: None,
            cheat: std::array::from_fn(|_| (0, vec![])),
        }
    }
    pub fn release_all(&mut self) {
        self.held = [false; 256];
        self.pause = false;
        self.save = None;
    }
    pub fn demo_quit_held(&self) -> bool {
        self.held[b'q' as usize]
    }
    pub fn post(&mut self, key: u8, down: bool) {
        if self.events.len() >= 64 {
            self.events.clear();
        }
        self.events.push_back((key, down));
    }
}

impl Game {
    pub fn handle_events(&mut self) {
        while let Some((k, d)) = self.input.events.pop_front() {
            if self.doom2() && self.wad.check("MAP01").is_none() {
                continue;
            }
            self.event(k, d);
        }
    }
    fn event(&mut self, k: u8, down: bool) {
        if self.menu_key(k, down) {
            return;
        }
        if self.phase == Phase::Level && down && k == K_F12 && (self.opt.singledemo || self.deathmatch == 0) {
            loop {
                self.displayplayer = (self.displayplayer + 1) % 4;
                if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer {
                    break;
                }
            }
            return;
        }
        if self.action == Action::Nothing && !self.opt.singledemo && (self.demoplayback || self.phase == Phase::Title) {
            if down {
                self.menu_open();
            }
            return;
        }
        if self.phase == Phase::Level {
            if self.hu_key(k, down) {
                return;
            }
            if down {
                self.cheat_key(k);
            }
            if self.am_key(k, down) {
                return;
            }
        }
        if self.phase == Phase::Finale && self.f_key(down) {
            return;
        }
        if down && k == K_PAUSE {
            self.input.pause = true;
        } else {
            self.input.held[k as usize] = down;
        }
    }
    pub fn build_cmd(&mut self) -> Cmd {
        let h = |k: u8| self.input.held[k as usize];
        let mut c = Cmd::default();
        let fast = h(K_SHIFT) as usize;
        let strafe = h(K_ALT);
        let t = self.opt.turbo;
        let sp = |v: i32| v * t / 100;
        let fwd = [sp(25), sp(50)];
        let side_ = [sp(24), sp(40)];
        let (mut f, mut s, mut turn) = (0i32, 0i32, 0i32);
        let held = if h(K_LEFT) || h(K_RIGHT) { self.input.turnheld + 1 } else { 0 };
        let ts = if held < 6 { 320 } else { [640, 1280][fast] };
        if h(K_RIGHT) {
            if strafe {
                s += side_[fast]
            } else {
                turn -= ts
            }
        }
        if h(K_LEFT) {
            if strafe {
                s -= side_[fast]
            } else {
                turn += ts
            }
        }
        if h(K_UP) {
            f += fwd[fast]
        }
        if h(K_DOWN) {
            f -= fwd[fast]
        }
        if h(b'.') {
            s += side_[fast]
        }
        if h(b',') {
            s -= side_[fast]
        }
        if h(K_CTRL) {
            c.buttons |= BT_ATTACK
        }
        if h(b' ') {
            c.buttons |= BT_USE
        }
        if let Some(n) = (0..8).find(|&n| h(b'1' + n)) {
            c.buttons |= BT_CHANGE | n << 3;
        }
        self.input.turnheld = held;
        c.forward = f.clamp(-fwd[1], fwd[1]) as i8;
        c.side = s.clamp(-fwd[1], fwd[1]) as i8;
        c.turn = turn as i16;
        c.chat = self.hu.queue.pop_front().unwrap_or(0);
        if std::mem::take(&mut self.input.pause) {
            c.buttons = BT_SPECIAL | 1;
        }
        if let Some(n) = self.input.save.take() {
            c.buttons = BT_SPECIAL | 2 | (n as u8) << 2;
        }
        if self.demorecording {
            let d = c.turn.wrapping_add(self.input.carry);
            c.turn = (d.wrapping_add(128) >> 8) << 8;
            self.input.carry = d.wrapping_sub(c.turn);
        }
        c
    }

    // ------------------------------------------------------------ cheats (§9)
    /// true if cheat i is now complete
    fn cheat_step(&mut self, i: usize, name: &str, params: usize, key: u8) -> bool {
        let seq = &self.d.cheats[name];
        let (pos, par) = &mut self.input.cheat[i];
        if *pos < seq.len() {
            if seq[*pos] == key {
                *pos += 1;
                par.clear();
            } else {
                *pos = 0;
            }
        } else if par.len() < params {
            par.push(key);
        }
        if *pos >= seq.len() && par.len() >= params {
            *pos = 0;
            return true;
        }
        false
    }
    pub fn cheat_key(&mut self, key: u8) {
        if self.netgame {
            return;
        }
        if self.skill != 4 {
            self.cheats(key);
        }
        if self.cheat_step(16, "level warp", 2, key) {
            self.cheat_level();
        }
    }
    fn say(&mut self, key: &str) {
        let t = self.d.text(key);
        self.players[self.consoleplayer].message = Some(t);
    }
    fn cheats(&mut self, key: u8) {
        let c = self.consoleplayer;
        let clip = if self.doom2() { "no clipping 2" } else { "no clipping 1" };
        let first = [("god mode", 0), ("ammo", 0), ("ammo & keys", 0), ("change music", 2), (clip, 0)];
        for (i, (n, p)) in first.into_iter().enumerate() {
            if !self.cheat_step(i, n, p, key) {
                continue;
            }
            let pl = &mut self.players[c];
            match i {
                0 => {
                    pl.cheats ^= CF_GODMODE;
                    if pl.cheats & CF_GODMODE != 0 {
                        pl.health = 100;
                        let mo = pl.mo;
                        if mo >= 0 {
                            self.mobjs[mo as usize].health = 100;
                        }
                        self.say("cheat god mode on");
                    } else {
                        self.say("cheat god mode off");
                    }
                }
                1 | 2 => {
                    pl.armor = 200;
                    pl.armortype = 2;
                    pl.owned = [true; 9];
                    pl.ammo = pl.maxammo;
                    if i == 2 {
                        pl.cards = [true; 6];
                    }
                    self.say(if i == 2 { "cheat weapons and keys" } else { "cheat weapons" });
                }
                3 => {
                    let k = &self.input.cheat[3].1;
                    let (a, b) = (k[0] as i32 - 48, k[1] as i32 - 48);
                    let (n, max, base) = if self.doom2() || !self.ultimate {
                        (10 * a + b - 1, 34, "runnin")
                    } else {
                        (9 * (a - 1) + b - 1, 31, "e1m1")
                    };
                    self.say("cheat music");
                    if n > max {
                        self.say("cheat no such music");
                    } else {
                        let s = self.d.music.iter().position(|m| m == base).unwrap() as i32 + n;
                        match self.d.music.get(s.max(0) as usize).cloned() {
                            Some(m) if s > 0 => self.change_music(&m, true),
                            _ => crate::fatal("Bad music number"),
                        }
                    }
                }
                _ => {
                    pl.cheats ^= CF_NOCLIP;
                    let on = pl.cheats & CF_NOCLIP != 0;
                    self.say(if on { "cheat no clipping on" } else { "cheat no clipping off" });
                }
            }
            break;
        }
        for (i, n) in ["invincibility", "berserk", "invisibility", "radiation suit", "auto-map", "lite-amp goggles"].into_iter().enumerate() {
            if self.cheat_step(5 + i, n, 0, key) {
                if self.players[c].powers[i] == 0 {
                    self.give_power(c, i);
                } else {
                    self.players[c].powers[i] = (i != PW_STRENGTH) as i32;
                }
                self.say("cheat power-up toggled");
            }
        }
        if self.cheat_step(11, "behold menu", 0, key) {
            self.say("cheat power-up list");
        } else if self.cheat_step(12, "chainsaw", 0, key) {
            self.players[c].owned[7] = true;
            self.players[c].powers[PW_INVUL] = 1;
            self.say("cheat chainsaw");
        } else if self.cheat_step(13, "player position", 0, key) {
            let mo = self.players[c].mo;
            if mo >= 0 {
                let m = &self.mobjs[mo as usize];
                let mut t = self.d.text("cheat position");
                for v in [m.angle, m.x as u32, m.y as u32] {
                    t = t.replacen("%x", &format!("{v:x}"), 1);
                }
                self.players[c].message = Some(t);
            }
        }
    }
    fn cheat_level(&mut self) {
        let k = &self.input.cheat[16].1;
        let (a, b) = (k[0] as i32 - 48, k[1] as i32 - 48);
        let (e, m) = if self.doom2() { (0, 10 * a + b) } else { (a, b) };
        let ok = if self.doom2() { (1..=40).contains(&m) } else { e >= 1 && e <= if self.ultimate { 4 } else { 3 } && (1..=9).contains(&m) };
        if ok {
            self.say("cheat changing level");
            self.action = Action::NewGame(self.skill, e, m);
        }
    }
}
