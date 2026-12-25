//! Making commands from the input (chapter 01 §2.5-§2.6, Views §4 "Moving", Paint §5 diving).
use crate::game::fixed::*;
use crate::game::*;
use crate::input::*;
use crate::settings::Settings;

pub const FORWARDMOVE: [i32; 2] = [25, 50];
pub const SIDEMOVE: [i32; 2] = [24, 40];
pub const ANGLETURN: [i32; 3] = [640, 1280, 320];

#[derive(Default)]
pub struct CmdBuilder {
    pub gamekeydown: std::collections::HashSet<i32>,
    pub mousebuttons: [bool; 8],
    pub mousex: i32,
    pub mousey: i32,
    pub turnheld: i32,
    pub dclicktime: i32,
    pub dclickstate: bool,
    pub dclicks: i32,
    pub dclicktime2: i32,
    pub dclickstate2: bool,
    pub dclicks2: i32,
    pub sendpause: bool,
    pub sendsave: Option<i32>,
    pub next_weapon: i32,
    pub forwardmove: [i32; 2],
    pub sidemove: [i32; 2],
    pub ticdup: i32,
    pub record_rest: i16,
    // views 2/3
    pub mouse_aim: bool,
    pub pointer: (i32, i32),
    pub last_mouse_tic: i64,
    pub last_dir: Option<Angle>,
    pub wanted_target: Option<(Fixed, Fixed)>,
}

impl CmdBuilder {
    pub fn new(turbo: i32) -> CmdBuilder {
        CmdBuilder {
            forwardmove: [FORWARDMOVE[0] * turbo / 100, FORWARDMOVE[1] * turbo / 100],
            sidemove: [SIDEMOVE[0] * turbo / 100, SIDEMOVE[1] * turbo / 100],
            ticdup: 1,
            pointer: (320, 100),
            ..Default::default()
        }
    }

    pub fn clear(&mut self) {
        self.gamekeydown.clear();
        self.mousebuttons = [false; 8];
        self.mousex = 0;
        self.mousey = 0;
        self.sendpause = false;
        self.sendsave = None;
    }

    /// Chapter 01 §2.2 step 6.
    pub fn responder(&mut self, s: &Settings, ev: &InputEvent, now_tic: i64) {
        match *ev {
            InputEvent::KeyDown(k) => {
                if k == s.key_pause {
                    self.sendpause = true;
                    return;
                }
                if k == s.key_prevweapon && k != 0 {
                    self.next_weapon = -1;
                } else if k == s.key_nextweapon && k != 0 {
                    self.next_weapon = 1;
                }
                self.gamekeydown.insert(k);
            }
            InputEvent::KeyUp(k) => {
                self.gamekeydown.remove(&k);
            }
            InputEvent::Mouse { buttons, dx, dy } => {
                for i in 0..3 {
                    self.mousebuttons[i] = buttons & (1 << i) != 0;
                }
                self.mousex = dx * (s.mouse_sensitivity + 5) / 10;
                self.mousey = dy * (s.mouse_sensitivity + 5) / 10;
                if buttons != 0 {
                    self.mouse_aim = true;
                    self.last_mouse_tic = now_tic;
                }
            }
            InputEvent::MouseMotion { dx, dy } => {
                if dx != 0 || dy != 0 {
                    self.mouse_aim = true;
                    self.last_mouse_tic = now_tic;
                }
                self.pointer.0 = (self.pointer.0 + dx).clamp(0, 639);
                self.pointer.1 = (self.pointer.1 + dy).clamp(0, 335);
            }
        }
    }

    fn key(&self, k: i32) -> bool {
        k != 0 && self.gamekeydown.contains(&k)
    }
    fn mb(&self, b: i32) -> bool {
        b >= 0 && (b as usize) < 8 && self.mousebuttons[b as usize]
    }

    fn next_weapon_num(&self, game: &Game, dir: i32) -> Option<u8> {
        let p = &game.players[game.consoleplayer];
        const ORDER: [usize; 9] = [WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG];
        let start = if p.pendingweapon != WP_NOCHANGE { p.pendingweapon } else { p.readyweapon };
        let si = ORDER.iter().position(|&w| w == start).unwrap_or(0);
        let mut i = si;
        loop {
            i = (i as i32 + dir).rem_euclid(9) as usize;
            if i == si {
                break;
            }
            let w = ORDER[i];
            let mut ok = p.weaponowned[w];
            if w == WP_SUPERSHOTGUN && !game.commercial {
                ok = false;
            }
            if (w == WP_PLASMA || w == WP_BFG) && game.gamemode == GameMode::Shareware {
                ok = false;
            }
            if w == WP_FIST && p.weaponowned[WP_CHAINSAW] && p.powers[PW_STRENGTH] == 0 {
                ok = false;
            }
            if game.variant_on && w == WP_BFG && p.storm < 100 {
                ok = false;
            }
            if ok {
                break;
            }
        }
        let w = ORDER[i];
        Some(match w {
            WP_CHAINSAW => 0,
            WP_SUPERSHOTGUN => 2,
            w => w as u8,
        })
    }

    /// Makes one command. `screen_view` is Some((view, up_angle, predicted body angle, aim target)) in views 2/3.
    pub fn build(&mut self, game: &Game, s: &Settings, screen: Option<ScreenControl>, recording: bool) -> TicCmd {
        let mut cmd = TicCmd::default();
        let strafe = self.key(s.key_strafe) || self.mb(s.mouseb_strafe);
        let speed = (self.key(s.key_speed) || self.mb(s.mouseb_speed)) as usize;
        let mut forward = 0i32;
        let mut side = 0i32;
        let screenmode = screen.is_some();

        if !screenmode {
            if self.key(s.key_right) || self.key(s.key_left) {
                self.turnheld += self.ticdup;
            } else {
                self.turnheld = 0;
            }
            let tspeed = if self.turnheld < 6 { 2 } else { speed };
            if strafe {
                if self.key(s.key_right) {
                    side += self.sidemove[speed];
                }
                if self.key(s.key_left) {
                    side -= self.sidemove[speed];
                }
            } else {
                if self.key(s.key_right) {
                    cmd.angleturn = cmd.angleturn.wrapping_sub(ANGLETURN[tspeed] as i16);
                }
                if self.key(s.key_left) {
                    cmd.angleturn = cmd.angleturn.wrapping_add(ANGLETURN[tspeed] as i16);
                }
            }
            if self.key(s.key_up) {
                forward += self.forwardmove[speed];
            }
            if self.key(s.key_down) {
                forward -= self.forwardmove[speed];
            }
            if self.key(s.key_straferight) {
                side += self.sidemove[speed];
            }
            if self.key(s.key_strafeleft) {
                side -= self.sidemove[speed];
            }
        }
        if self.key(s.key_fire) || self.mb(s.mouseb_fire) {
            cmd.buttons |= BT_ATTACK;
        }
        if self.key(s.key_use) || self.mb(s.mouseb_use) {
            cmd.buttons |= BT_USE;
            self.dclicks = 0;
        }
        if self.key(s.key_dive) || self.mb(s.mouseb_dive) {
            cmd.buttons |= BT_DIVE;
        }
        if self.next_weapon != 0 && game.gamestate == GameState::Level {
            if let Some(w) = self.next_weapon_num(game, self.next_weapon) {
                cmd.buttons |= BT_CHANGE | (w << BT_WEAPONSHIFT);
            }
        } else {
            for i in 0..8 {
                if self.key(s.key_weapon[i]) {
                    cmd.buttons |= BT_CHANGE | ((i as u8) << BT_WEAPONSHIFT);
                    break;
                }
            }
        }
        self.next_weapon = 0;
        if !screenmode {
            if self.mb(s.mouseb_forward) {
                forward += self.forwardmove[speed];
            }
            if s.dclick_use != 0 {
                let bstrafe = self.mb(s.mouseb_forward);
                if bstrafe != self.dclickstate && self.dclicktime > 1 {
                    self.dclickstate = bstrafe;
                    if self.dclickstate {
                        self.dclicks += 1;
                    }
                    if self.dclicks == 2 {
                        cmd.buttons |= BT_USE;
                        self.dclicks = 0;
                    } else {
                        self.dclicktime = 0;
                    }
                } else {
                    self.dclicktime += self.ticdup;
                    if self.dclicktime > 20 {
                        self.dclicks = 0;
                        self.dclickstate = false;
                    }
                }
                let bstrafe = self.mb(s.mouseb_strafe);
                if bstrafe != self.dclickstate2 && self.dclicktime2 > 1 {
                    self.dclickstate2 = bstrafe;
                    if self.dclickstate2 {
                        self.dclicks2 += 1;
                    }
                    if self.dclicks2 == 2 {
                        cmd.buttons |= BT_USE;
                        self.dclicks2 = 0;
                    } else {
                        self.dclicktime2 = 0;
                    }
                } else {
                    self.dclicktime2 += self.ticdup;
                    if self.dclicktime2 > 20 {
                        self.dclicks2 = 0;
                        self.dclickstate2 = false;
                    }
                }
            }
            forward += self.mousey;
            if strafe {
                side += self.mousex * 2;
            } else {
                cmd.angleturn = cmd.angleturn.wrapping_sub((self.mousex * 8) as i16);
            }
        }
        self.mousex = 0;
        self.mousey = 0;

        if let Some(sc) = screen {
            // Views 2/3: movement keys are screen directions
            let up = self.key(s.key_up) || self.key(b'w' as i32);
            let down = self.key(s.key_down) || self.key(b's' as i32);
            let left = self.key(s.key_left) || self.key(b'a' as i32) || self.key(s.key_strafeleft);
            let right = self.key(s.key_right) || self.key(b'd' as i32) || self.key(s.key_straferight);
            let vy = up as i32 - down as i32;
            let vx = right as i32 - left as i32;
            let move_dir: Option<f64> = if vx != 0 || vy != 0 {
                let up_a = sc.up_angle;
                // screen up = up_a, screen right = up_a - 90
                let a = (vy as f64).atan2(vx as f64); // 0 = right, pi/2 = up
                Some(up_a - std::f64::consts::FRAC_PI_2 + a)
            } else {
                None
            };
            // wanted direction
            let body = sc.predicted_angle;
            let mut wanted: Option<Angle> = None;
            if self.mouse_aim {
                if let Some((tx, ty)) = sc.aim {
                    let dx = (tx as f64 - sc.body_x as f64) / 65536.0;
                    let dy = (ty as f64 - sc.body_y as f64) / 65536.0;
                    if dx * dx + dy * dy >= 256.0 {
                        wanted = Some(rad_to_angle(dy.atan2(dx)));
                    }
                }
            } else if !strafe {
                if let Some(m) = move_dir {
                    wanted = Some(rad_to_angle(m));
                    self.last_dir = wanted;
                } else if let Some(l) = self.last_dir {
                    wanted = Some(l);
                }
            }
            let mut turn: i16 = 0;
            if let Some(w) = wanted {
                let diff = w.wrapping_sub(body) as i32;
                let mut t = (diff >> 16) / self.ticdup.max(1);
                if recording {
                    t = ((t + 128) & !255) as i32;
                }
                turn = t as i16;
            }
            cmd.angleturn = turn;
            if let Some(m) = move_dir {
                let facing = body.wrapping_add(((turn as i32) << 16) as u32);
                let f = facing as f64 / 4294967296.0 * std::f64::consts::TAU;
                let d = m - f;
                let size = self.forwardmove[speed] as f64;
                forward = (size * d.cos()).round() as i32;
                side = (-size * d.sin()).round() as i32;
                side = side.clamp(-self.sidemove[1], self.sidemove[1]);
            }
        }

        let maxf = self.forwardmove[1];
        forward = forward.clamp(-maxf, maxf);
        side = side.clamp(-maxf, maxf);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        if self.sendpause {
            self.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if let Some(slot) = self.sendsave.take() {
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((slot as u8) << BTS_SAVESHIFT);
        }
        if recording && screen.is_none() {
            let exact = cmd.angleturn.wrapping_add(self.record_rest);
            let rounded = ((exact as u16).wrapping_add(128) & 0xff00) as i16;
            self.record_rest = exact.wrapping_sub(rounded);
            cmd.angleturn = rounded;
        }
        cmd
    }
}

pub fn rad_to_angle(r: f64) -> Angle {
    let t = r / std::f64::consts::TAU;
    let t = t - t.floor();
    (t * 4294967296.0) as u64 as u32
}

#[derive(Clone, Copy, Debug)]
pub struct ScreenControl {
    /// map angle of "up" on the screen, radians
    pub up_angle: f64,
    pub predicted_angle: Angle,
    pub body_x: Fixed,
    pub body_y: Fixed,
    pub aim: Option<(Fixed, Fixed)>,
}

pub fn _unused(_: Fixed) -> Fixed {
    fixed_mul(0, 0)
}
