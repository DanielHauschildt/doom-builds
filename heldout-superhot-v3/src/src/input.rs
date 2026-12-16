//! Key events, ticcmd building (spec/01 2) and cheats (spec/01 12).
use crate::game::Game;
use crate::tables::*;
use crate::types::*;

pub const KEY_RIGHT: u8 = 0xAE;
pub const KEY_LEFT: u8 = 0xAC;
pub const KEY_UP: u8 = 0xAD;
pub const KEY_DOWN: u8 = 0xAF;
pub const KEY_ESCAPE: u8 = 27;
pub const KEY_ENTER: u8 = 13;
pub const KEY_TAB: u8 = 9;
pub const KEY_BACKSPACE: u8 = 127;
pub const KEY_PAUSE: u8 = 0xFF;
pub const KEY_RSHIFT: u8 = 0x80 + 0x36;
pub const KEY_RCTRL: u8 = 0x80 + 0x1D;
pub const KEY_RALT: u8 = 0x80 + 0x38;
pub const KEY_F1: u8 = 0x80 + 0x3B;
pub const KEY_F11: u8 = 0x80 + 0x57;
pub const KEY_F12: u8 = 0x80 + 0x58;

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Down(u8),
    Up(u8),
    /// buttons (bit 0 left, 1 right, 2 middle), right and forward motion
    Mouse(u8, i32, i32),
}

/// A typed key sequence followed by `params` free characters.
pub struct Cheat {
    seq: &'static [u8],
    params: usize,
    pos: usize,
    par: [u8; 2],
}

impl Cheat {
    pub const fn new(seq: &'static [u8], params: usize) -> Cheat {
        Cheat { seq, params, pos: 0, par: [0; 2] }
    }
    /// A mismatching key restarts the sequence without being tested again.
    pub fn check(&mut self, key: u8) -> bool {
        if self.pos >= self.seq.len() {
            self.par[self.pos - self.seq.len()] = key;
            self.pos += 1;
        } else if self.seq[self.pos] == key {
            self.pos += 1;
        } else {
            self.pos = 0;
        }
        let done = self.pos == self.seq.len() + self.params;
        if done {
            self.pos = 0;
        }
        done
    }
}

pub struct Input {
    /// the local player's command for the next tic
    pub cmd: TicCmd,
    keys: [bool; 256],
    turnheld: i32,
    buttons: u8,
    mouse: (i32, i32),
    pub sensitivity: i32,
    pub forwardmove: [i32; 2],
    pub sidemove: [i32; 2],
    sendpause: bool,
    pub sendsave: bool,
    god: Cheat,
    fa: Cheat,
    kfa: Cheat,
    mus: Cheat,
    noclip: [Cheat; 2],
    power: [Cheat; 6],
    behold: Cheat,
    choppers: Cheat,
    mypos: Cheat,
    clev: Cheat,
}

impl Default for Input {
    fn default() -> Input {
        Input {
            cmd: TicCmd::default(),
            keys: [false; 256],
            turnheld: 0,
            buttons: 0,
            mouse: (0, 0),
            sensitivity: 5,
            forwardmove: [25, 50],
            sidemove: [24, 40],
            sendpause: false,
            sendsave: false,
            god: Cheat::new(b"iddqd", 0),
            fa: Cheat::new(b"idfa", 0),
            kfa: Cheat::new(b"idkfa", 0),
            mus: Cheat::new(b"idmus", 2),
            noclip: [Cheat::new(b"idspispopd", 0), Cheat::new(b"idclip", 0)],
            power: [
                Cheat::new(b"idbeholdv", 0),
                Cheat::new(b"idbeholds", 0),
                Cheat::new(b"idbeholdi", 0),
                Cheat::new(b"idbeholdr", 0),
                Cheat::new(b"idbeholda", 0),
                Cheat::new(b"idbeholdl", 0),
            ],
            behold: Cheat::new(b"idbehold", 0),
            choppers: Cheat::new(b"idchoppers", 0),
            mypos: Cheat::new(b"idmypos", 0),
            clev: Cheat::new(b"idclev", 2),
        }
    }
}

impl Input {
    /// on every level load
    pub fn clear(&mut self) {
        self.keys = [false; 256];
        self.mouse = (0, 0);
        self.buttons = 0;
        self.sendpause = false;
        self.sendsave = false;
    }

    pub fn held(&self, key: u8) -> bool {
        self.keys[key as usize]
    }

    /// -turbo
    pub fn turbo(&mut self, percent: i32) {
        for v in self.forwardmove.iter_mut().chain(&mut self.sidemove) {
            *v = *v * percent / 100;
        }
    }

    /// G_BuildTiccmd
    pub fn build(&mut self, slot: i32) -> TicCmd {
        let k = |c: u8| self.keys[c as usize];
        let strafe = k(KEY_RALT) || self.buttons & 2 != 0;
        let speed = k(KEY_RSHIFT) as usize;
        let (right, left) = (k(KEY_RIGHT), k(KEY_LEFT));
        self.turnheld = if right || left { self.turnheld + 1 } else { 0 };
        let turn = if self.turnheld < 6 { 320 } else { [640, 1280][speed] };
        let axis = |plus: bool, minus: bool, v: i32| (plus as i32 - minus as i32) * v;
        let mut side = axis(k(b'.'), k(b','), self.sidemove[speed]);
        let mut angle = 0;
        if strafe {
            side += axis(right, left, self.sidemove[speed]);
        } else {
            angle = axis(left, right, turn);
        }
        let mut forward = axis(k(KEY_UP), k(KEY_DOWN), self.forwardmove[speed]);
        let mut buttons = 0;
        if k(KEY_RCTRL) || self.buttons & 1 != 0 {
            buttons |= BT_ATTACK;
        }
        if k(b' ') {
            buttons |= BT_USE;
        }
        if let Some(i) = (0..8).find(|i| k(b'1' + i)) {
            buttons |= BT_CHANGE | (i << 3);
        }
        if self.buttons & 4 != 0 {
            forward += self.forwardmove[speed];
        }
        forward += self.mouse.1;
        if strafe {
            side += self.mouse.0 * 2;
        } else {
            angle -= self.mouse.0 * 8;
        }
        self.mouse = (0, 0);
        let max = self.forwardmove[1];
        if self.sendpause {
            self.sendpause = false;
            buttons = BT_SPECIAL | 1;
        }
        if self.sendsave {
            self.sendsave = false;
            buttons = BT_SPECIAL | 2 | (slot << 2) as u8;
        }
        TicCmd {
            forwardmove: forward.min(max).max(-max) as i8,
            sidemove: side.min(max).max(-max) as i8,
            angleturn: angle as i16,
            buttons,
            ..Default::default()
        }
    }
}

impl Game {
    /// D_ProcessEvents for one event
    pub fn d_event(&mut self, ev: Event) {
        if !self.m_responder(ev) {
            self.g_responder(ev);
        }
    }

    fn g_responder(&mut self, ev: Event) {
        let level = self.gamestate == GState::Level;
        if let Event::Down(KEY_F12) = ev {
            if level && (self.singledemo || self.deathmatch == 0) {
                loop {
                    self.displayplayer = (self.displayplayer + 1) % 4;
                    if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer {
                        return;
                    }
                }
            }
        }
        if self.gameaction == GAction::Nothing
            && !self.singledemo
            && (self.demoplayback || self.gamestate == GState::DemoScreen)
        {
            if matches!(ev, Event::Down(_)) || matches!(ev, Event::Mouse(b, ..) if b != 0) {
                self.m_start_control_panel();
            }
            return;
        }
        match ev {
            Event::Down(key) => {
                if level {
                    self.st_key(key);
                    if self.am_key(key) {
                        return;
                    }
                }
                if self.gamestate == GState::Finale && self.f_key() {
                    return;
                }
                if key == KEY_PAUSE {
                    self.input.sendpause = true;
                } else {
                    self.input.keys[key as usize] = true;
                }
            }
            Event::Up(key) => {
                if level {
                    self.am_keyup(key);
                }
                self.input.keys[key as usize] = false;
            }
            Event::Mouse(b, x, y) => {
                let i = &mut self.input;
                i.buttons = b;
                i.mouse = (x * (i.sensitivity + 5) / 10, y * (i.sensitivity + 5) / 10);
            }
        }
    }

    /// ST_Responder: cheats
    pub fn st_key(&mut self, key: u8) {
        let pn = self.consoleplayer;
        let com = self.mode == GameMode::Commercial;
        if !self.netgame {
            if self.input.god.check(key) {
                self.players[pn].cheats ^= CF_GODMODE;
                if self.players[pn].cheats & CF_GODMODE != 0 {
                    let m = self.players[pn].mo;
                    if m != NIL {
                        self.mo[m].health = 100;
                    }
                    self.players[pn].health = 100;
                    self.msg(pn, "STSTR_DQDON");
                } else {
                    self.msg(pn, "STSTR_DQDOFF");
                }
            } else if self.input.fa.check(key) {
                self.cheat_arms(pn);
                self.msg(pn, "STSTR_FAADDED");
            } else if self.input.kfa.check(key) {
                self.cheat_arms(pn);
                self.players[pn].cards = [true; 6];
                self.msg(pn, "STSTR_KFAADDED");
            } else if self.input.mus.check(key) {
                let [a, b] = self.input.mus.par.map(|c| c as i32);
                // executables before Ultimate use the Doom II numbering everywhere
                let two = com || self.ver < Ver::Ultimate;
                let (n, m) = if two {
                    let n = (a - 48) * 10 + b - 48;
                    (n, mus_runnin as i32 + n - 1)
                } else {
                    let n = (a - 49) * 9 + b - 49;
                    (n, mus_e1m1 as i32 + n)
                };
                if n > if two { 35 } else { 31 } || m < 1 {
                    self.msg(pn, "STSTR_NOMUS");
                } else {
                    self.msg(pn, "STSTR_MUS");
                    self.s_change_music(m as usize);
                }
            } else if self.input.noclip[0].check(key) || self.input.noclip[1].check(key) {
                self.players[pn].cheats ^= CF_NOCLIP;
                let on = self.players[pn].cheats & CF_NOCLIP != 0;
                self.msg(pn, if on { "STSTR_NCON" } else { "STSTR_NCOFF" });
            }
            for i in 0..6 {
                if self.input.power[i].check(key) {
                    let v = self.players[pn].powers[i];
                    if v == 0 {
                        self.p_give_power(pn, i);
                    } else {
                        self.players[pn].powers[i] = (i != PW_STRENGTH) as i32;
                    }
                    self.msg(pn, "STSTR_BEHOLDX");
                }
            }
            if self.input.behold.check(key) {
                self.msg(pn, "STSTR_BEHOLD");
            } else if self.input.choppers.check(key) {
                self.players[pn].weaponowned[7] = true;
                self.players[pn].powers[PW_INVULNERABILITY] = 1;
                self.msg(pn, "STSTR_CHOPPERS");
            } else if self.input.mypos.check(key) {
                let m = &self.mo[self.players[pn].mo];
                self.players[pn].message = Some(format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x, m.y));
            }
        }
        if self.input.clev.check(key) {
            let [a, b] = self.input.clev.par.map(|c| c as i32 - 48);
            let (ep, map) = if com { (1, a * 10 + b) } else { (a, b) };
            let (maxe, maxm) = match self.mode {
                GameMode::Commercial => (1, 34),
                GameMode::Retail => (4, 9),
                GameMode::Registered => (3, 9),
                _ => (1, 9),
            };
            let lump = if com { format!("MAP{map:02}") } else { format!("E{ep}M{map}") };
            if ep < 1 || map < 1 || ep > maxe || map > maxm || self.wad.check(&lump).is_none() {
                return;
            }
            self.msg(pn, "STSTR_CLEV");
            self.g_defered_init_new(self.gameskill, ep, map);
        }
    }

    fn cheat_arms(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.armorpoints = 200;
        p.armortype = 2;
        p.weaponowned = [true; 9];
        p.ammo = p.maxammo;
    }
}
