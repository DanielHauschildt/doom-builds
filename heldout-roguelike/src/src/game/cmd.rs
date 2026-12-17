//! Making commands (chapter 01 §2.5), controls and cheats (§9).
use super::*;
use crate::input::*;

#[derive(Clone)]
pub struct Controls {
    pub key_right: i32,
    pub key_left: i32,
    pub key_up: i32,
    pub key_down: i32,
    pub key_strafeleft: i32,
    pub key_straferight: i32,
    pub key_fire: i32,
    pub key_use: i32,
    pub key_strafe: i32,
    pub key_speed: i32,
    pub key_pause: i32,
    pub key_spy: i32,
    pub key_weapon: [i32; 8],
    pub key_prevweapon: i32,
    pub key_nextweapon: i32,
    pub mouseb_fire: i32,
    pub mouseb_strafe: i32,
    pub mouseb_forward: i32,
    pub mouseb_speed: i32,
    pub mouseb_backward: i32,
    pub mouseb_use: i32,
    pub mouseb_prevweapon: i32,
    pub mouseb_nextweapon: i32,
    pub joyb_fire: i32,
    pub joyb_strafe: i32,
    pub joyb_use: i32,
    pub joyb_speed: i32,
    pub dclick_use: bool,
    pub use_mouse: bool,
}

impl Default for Controls {
    fn default() -> Self {
        Controls {
            key_right: KEY_RIGHTARROW,
            key_left: KEY_LEFTARROW,
            key_up: KEY_UPARROW,
            key_down: KEY_DOWNARROW,
            key_strafeleft: b',' as i32,
            key_straferight: b'.' as i32,
            key_fire: KEY_RCTRL,
            key_use: b' ' as i32,
            key_strafe: KEY_RALT,
            key_speed: KEY_RSHIFT,
            key_pause: KEY_PAUSE,
            key_spy: KEY_F12,
            key_weapon: [b'1' as i32, b'2' as i32, b'3' as i32, b'4' as i32, b'5' as i32, b'6' as i32, b'7' as i32, b'8' as i32],
            key_prevweapon: -1,
            key_nextweapon: -1,
            mouseb_fire: 0,
            mouseb_strafe: 1,
            mouseb_forward: 2,
            mouseb_speed: 3,
            mouseb_backward: -1,
            mouseb_use: -1,
            mouseb_prevweapon: 4,
            mouseb_nextweapon: 5,
            joyb_fire: 0,
            joyb_strafe: 1,
            joyb_use: 3,
            joyb_speed: 2,
            dclick_use: true,
            use_mouse: true,
        }
    }
}

#[derive(Default)]
pub struct InputState {
    pub cfg: Controls,
    pub gamekeydown: Vec<bool>,
    pub mousebuttons: [bool; 8],
    pub joybuttons: [bool; 8],
    pub mousex: i32,
    pub mousey: i32,
    pub joyx: i32,
    pub joyy: i32,
    pub turnheld: i32,
    pub sendpause: bool,
    pub next_weapon_req: i32,
    pub dclick: [(bool, i32, i32); 2],
    pub feed_cheat_zero: bool,
    pub cheat_progress: Vec<usize>,
    pub cheat_params: Vec<u8>,
}

fn held(arr: &[bool], b: i32) -> bool {
    b >= 0 && (b as usize) < arr.len() && arr[b as usize]
}

impl InputState {
    pub fn clear(&mut self) {
        self.gamekeydown = vec![false; 256];
        self.mousebuttons = [false; 8];
        self.joybuttons = [false; 8];
        self.mousex = 0;
        self.mousey = 0;
        self.joyx = 0;
        self.joyy = 0;
        self.sendpause = false;
    }

    fn key(&self, k: i32) -> bool {
        k >= 0 && (k as usize) < self.gamekeydown.len() && self.gamekeydown[k as usize]
    }

    pub fn control_event(&mut self, ev: &Event, sens: i32) {
        if self.gamekeydown.len() < 256 {
            self.gamekeydown = vec![false; 256];
        }
        match *ev {
            Event::KeyDown(k) => {
                if k == self.cfg.key_pause {
                    self.sendpause = true;
                    return;
                }
                if k == self.cfg.key_nextweapon && k >= 0 {
                    self.next_weapon_req = 1;
                } else if k == self.cfg.key_prevweapon && k >= 0 {
                    self.next_weapon_req = -1;
                }
                if (0..256).contains(&k) {
                    self.gamekeydown[k as usize] = true;
                }
            }
            Event::KeyUp(k) => {
                if (0..256).contains(&k) {
                    self.gamekeydown[k as usize] = false;
                }
            }
            Event::Mouse { buttons, dx, dy } => {
                for i in 0..8 {
                    let now = buttons & (1 << i) != 0;
                    if now && !self.mousebuttons[i] {
                        if i as i32 == self.cfg.mouseb_nextweapon {
                            self.next_weapon_req = 1;
                        } else if i as i32 == self.cfg.mouseb_prevweapon {
                            self.next_weapon_req = -1;
                        }
                    }
                    self.mousebuttons[i] = now;
                }
                self.mousex = dx * (sens + 5) / 10;
                self.mousey = dy * (sens + 5) / 10;
            }
            Event::Joystick { buttons, x, y } => {
                for i in 0..8 {
                    self.joybuttons[i] = buttons & (1 << i) != 0;
                }
                self.joyx = x;
                self.joyy = y;
            }
        }
    }
}

impl Game {
    /// G_BuildTiccmd.
    pub fn build_ticcmd(&mut self) -> TicCmd {
        let t = self.turbo_scale;
        let fwd = [25 * t / 100, 50 * t / 100];
        let side = [24 * t / 100, 40 * t / 100];
        const TURN: [i32; 3] = [640, 1280, 320];
        let inp = &mut self.input;
        if inp.gamekeydown.len() < 256 {
            inp.gamekeydown = vec![false; 256];
        }
        let c = inp.cfg.clone();
        let mut cmd = TicCmd::default();
        let strafe = inp.key(c.key_strafe) || held(&inp.mousebuttons, c.mouseb_strafe) || held(&inp.joybuttons, c.joyb_strafe);
        let speed = (inp.key(c.key_speed) || held(&inp.joybuttons, c.joyb_speed) || held(&inp.mousebuttons, c.mouseb_speed) || c.joyb_speed >= 20) as usize;
        let mut forward = 0i32;
        let mut sidem = 0i32;
        let mut turn = 0i32;
        if inp.joyx != 0 || inp.key(c.key_right) || inp.key(c.key_left) {
            inp.turnheld += 1;
        } else {
            inp.turnheld = 0;
        }
        let tspeed = if inp.turnheld < 6 { 2 } else { speed };
        if strafe {
            if inp.key(c.key_right) {
                sidem += side[speed];
            }
            if inp.key(c.key_left) {
                sidem -= side[speed];
            }
            if inp.joyx > 0 {
                sidem += side[speed];
            }
            if inp.joyx < 0 {
                sidem -= side[speed];
            }
        } else {
            if inp.key(c.key_right) {
                turn -= TURN[tspeed];
            }
            if inp.key(c.key_left) {
                turn += TURN[tspeed];
            }
            if inp.joyx > 0 {
                turn -= TURN[tspeed];
            }
            if inp.joyx < 0 {
                turn += TURN[tspeed];
            }
        }
        if inp.key(c.key_up) {
            forward += fwd[speed];
        }
        if inp.key(c.key_down) {
            forward -= fwd[speed];
        }
        if inp.joyy < 0 {
            forward += fwd[speed];
        }
        if inp.joyy > 0 {
            forward -= fwd[speed];
        }
        if inp.key(c.key_strafeleft) {
            sidem -= side[speed];
        }
        if inp.key(c.key_straferight) {
            sidem += side[speed];
        }
        if inp.key(c.key_fire) || held(&inp.mousebuttons, c.mouseb_fire) || held(&inp.joybuttons, c.joyb_fire) {
            cmd.buttons |= BT_ATTACK;
        }
        if inp.key(c.key_use) || held(&inp.joybuttons, c.joyb_use) || held(&inp.mousebuttons, c.mouseb_use) {
            cmd.buttons |= BT_USE;
            inp.dclick[0].2 = 0;
        }
        let req = inp.next_weapon_req;
        inp.next_weapon_req = 0;
        if req != 0 && self.phase == Phase::Level {
            let w = next_weapon(&self.w, req);
            cmd.buttons |= BT_CHANGE | ((w as u8) << BT_WEAPONSHIFT);
        } else {
            for i in 0..8 {
                if inp.key(c.key_weapon[i]) {
                    cmd.buttons |= BT_CHANGE | ((i as u8) << BT_WEAPONSHIFT);
                    break;
                }
            }
        }
        if held(&inp.mousebuttons, c.mouseb_forward) {
            forward += fwd[speed];
        }
        if held(&inp.mousebuttons, c.mouseb_backward) {
            forward -= fwd[speed];
        }
        if c.dclick_use {
            let btns = [held(&inp.mousebuttons, c.mouseb_forward), held(&inp.mousebuttons, c.mouseb_strafe) || held(&inp.joybuttons, c.joyb_strafe)];
            for k in 0..2 {
                let (ref mut pos, ref mut time, ref mut count) = inp.dclick[k];
                if btns[k] != *pos && *time > 1 {
                    *pos = btns[k];
                    if *pos {
                        *count += 1;
                    }
                    if *count == 2 {
                        cmd.buttons |= BT_USE;
                        *count = 0;
                    } else {
                        *time = 0;
                    }
                } else {
                    *time += 1;
                    if *time > 20 {
                        *count = 0;
                        *pos = false;
                    }
                }
            }
        }
        forward += inp.mousey;
        if strafe {
            sidem += inp.mousex * 2;
        } else {
            turn -= inp.mousex * 8;
        }
        inp.mousex = 0;
        inp.mousey = 0;
        let maxm = fwd[1];
        forward = forward.clamp(-maxm, maxm);
        sidem = sidem.clamp(-maxm, maxm);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = sidem as i8;
        cmd.angleturn = turn as i16;
        if inp.sendpause {
            inp.sendpause = false;
            cmd.buttons = BT_SPECIAL | 1;
        }
        if self.demorec.is_some() {
            let desired = cmd.angleturn.wrapping_add(self.turn_carry);
            let rounded = (desired.wrapping_add(128) as u16 & 0xff00) as i16;
            self.turn_carry = desired.wrapping_sub(rounded);
            cmd.angleturn = rounded;
        }
        cmd
    }

    // ----------------------------------------------------------------- cheats (§9)
    fn cheat_check(&mut self, i: usize, key: i32) -> bool {
        let seq = self.w.info.cheats[i].clone();
        let params = if i == 0 || i == 14 { 2 } else { 0 };
        if self.input.cheat_progress.len() < 17 {
            self.input.cheat_progress = vec![0; 17];
            self.input.cheat_params = vec![0; 34];
        }
        let p = self.input.cheat_progress[i];
        if p < seq.len() {
            if key as u8 == seq[p].to_ascii_lowercase() && key > 0 && key < 256 {
                self.input.cheat_progress[i] += 1;
            } else {
                self.input.cheat_progress[i] = 0;
            }
        } else {
            self.input.cheat_params[i * 2 + (p - seq.len())] = key as u8;
            self.input.cheat_progress[i] += 1;
        }
        if self.input.cheat_progress[i] == seq.len() + params && seq.len() > 0 {
            self.input.cheat_progress[i] = 0;
            return true;
        }
        false
    }

    pub fn cheat_key(&mut self, key: i32) {
        if self.w.netgame {
            return;
        }
        let key = if (b'A' as i32..=b'Z' as i32).contains(&key) { key + 32 } else { key };
        let cp = self.w.consoleplayer;
        let Some(mo) = self.w.players[cp].mo else { return };
        let msg = |g: &mut Game, k: &str| {
            let t = g.w.info.text(k).to_string();
            g.w.players[cp].message = Some(t);
        };
        if self.w.gameskill != 4 {
            let noclip = if self.w.commercial { 6 } else { 5 };
            if self.cheat_check(2, key) {
                self.w.cheat_used = true;
                self.w.players[cp].cheats ^= CF_GODMODE;
                if self.w.players[cp].cheats & CF_GODMODE != 0 {
                    self.w.players[cp].health = 100;
                    self.w.mom(mo).health = 100;
                    msg(self, "cheat god mode on");
                } else {
                    msg(self, "cheat god mode off");
                }
            } else if self.cheat_check(4, key) {
                self.w.cheat_used = true;
                self.give_all(cp, false);
                msg(self, "cheat weapons");
            } else if self.cheat_check(3, key) {
                self.w.cheat_used = true;
                self.give_all(cp, true);
                msg(self, "cheat weapons and keys");
            } else if self.cheat_check(0, key) {
                let a = self.input.cheat_params[0] as i32 - b'0' as i32;
                let b = self.input.cheat_params[1] as i32 - b'0' as i32;
                let d1 = !self.w.commercial && self.w.version >= Version::Ultimate;
                match crate::sound::idmus_track(d1, a, b) {
                    Some(n) => {
                        self.w.cheat_used = true;
                        msg(self, "cheat music");
                        if let Some(s) = self.snd.as_mut() {
                            s.play_music_num(n, true);
                        }
                    }
                    None => msg(self, "cheat no such music"),
                }
            } else if self.cheat_check(noclip, key) {
                self.w.cheat_used = true;
                self.w.players[cp].cheats ^= CF_NOCLIP;
                if self.w.players[cp].cheats & CF_NOCLIP != 0 {
                    msg(self, "cheat no clipping on");
                } else {
                    msg(self, "cheat no clipping off");
                }
            }
            for i in 0..6 {
                if self.cheat_check(7 + i, key) {
                    self.w.cheat_used = true;
                    let pw = [PW_INVULNERABILITY, PW_STRENGTH, PW_INVISIBILITY, PW_IRONFEET, PW_ALLMAP, PW_INFRARED][i];
                    if self.w.players[cp].powers[pw] == 0 {
                        self.w.give_power(cp, pw);
                    } else if pw != PW_STRENGTH {
                        self.w.players[cp].powers[pw] = 1;
                    } else {
                        self.w.players[cp].powers[pw] = 0;
                    }
                    msg(self, "cheat power-up toggled");
                }
            }
            if self.cheat_check(13, key) {
                msg(self, "cheat power-up list");
            } else if self.cheat_check(1, key) {
                self.w.cheat_used = true;
                self.w.players[cp].weaponowned[WP_CHAINSAW as usize] = true;
                self.w.players[cp].powers[PW_INVULNERABILITY] = 1;
                msg(self, "cheat chainsaw");
            } else if self.cheat_check(15, key) {
                let m = self.w.mo(mo);
                self.w.players[cp].message = Some(format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x as u32, m.y as u32));
            }
        }
        if self.cheat_check(14, key) {
            let a = self.input.cheat_params[28] as i32 - b'0' as i32;
            let b = self.input.cheat_params[29] as i32 - b'0' as i32;
            let (ep, map) = if self.w.commercial {
                (1, a * 10 + b)
            } else {
                (a, b)
            };
            let ok = if self.w.commercial {
                (1..=40).contains(&map)
            } else {
                let maxep = if self.w.version >= Version::Ultimate { 4 } else { 3 };
                (1..=maxep).contains(&ep) && (1..=9).contains(&map)
            };
            if !ok {
                return;
            }
            if !self.map_exists(ep, map) {
                crate::fatal(&format!("W_GetNumForName: {} not found!", ui::map_name(self.w.commercial, ep, map)));
            }
            self.w.cheat_used = true;
            self.run.cheats = true;
            msg(self, "cheat changing level");
            let skill = self.w.gameskill;
            let seed = self.seed;
            self.pending = Some(Pending::NewGame { skill, episode: ep, map, seed, keep_mark: true });
        }
    }

    fn give_all(&mut self, cp: usize, keys: bool) {
        let p = &mut self.w.players[cp];
        p.armorpoints = 200;
        p.armortype = 2;
        p.weaponowned = [true; 9];
        p.ammo = p.maxammo;
        if keys {
            p.cards = [true; 6];
        }
    }
}

/// §2.6
fn next_weapon(w: &World, dir: i32) -> i32 {
    const ORDER: [i32; 9] = [WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG];
    let p = &w.players[w.consoleplayer];
    let cur = if p.pendingweapon != WP_NOCHANGE { p.pendingweapon } else { p.readyweapon };
    let start = ORDER.iter().position(|&x| x == cur).unwrap_or(0) as i32;
    let ok = |wp: i32| -> bool {
        if !p.weaponowned[wp as usize] {
            return false;
        }
        if wp == WP_SUPERSHOTGUN && !w.commercial {
            return false;
        }
        if (wp == WP_PLASMA || wp == WP_BFG) && w.gamemode == GameMode::Shareware {
            return false;
        }
        if wp == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && p.powers[PW_STRENGTH] == 0 {
            return false;
        }
        true
    };
    let mut i = start;
    loop {
        i = (i + dir).rem_euclid(9);
        if i == start || ok(ORDER[i as usize]) {
            break;
        }
    }
    match ORDER[i as usize] {
        x if x == WP_CHAINSAW => 0,
        x if x == WP_SUPERSHOTGUN => 2,
        x => x,
    }
}
