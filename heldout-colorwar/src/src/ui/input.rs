//! From keys and mouse to commands (chapter 01 §2, with §5 of the variant and §4 of the views), and cheats (chapter 01 §9).
use super::settings::key;
use crate::app::App;
use crate::draw::third::fl;
use crate::game::deh::CHEATS;
use crate::game::*;

#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// `c`: the key without Shift
    Down(u8),
    Up(u8),
    /// buttons that are down, movement to the right and forward
    Mouse(u32, i32, i32),
}

#[derive(Default, Clone, Copy)]
struct Click {
    state: bool,
    time: i32,
    count: i32,
}

pub struct Input {
    pub down: [bool; 256],
    buttons: u32,
    mx: i32,
    my: i32,
    held: i32,
    clicks: [Click; 2],
    weapon: i32,
    pub pause: bool,
    /// saving is wanted: slot
    pub save: Option<i32>,
    /// speeds in percent
    pub turbo: i32,
    /// pointer of views 2 and 3
    pub px: f32,
    pub py: f32,
    pub pointing: bool,
    idle: i32,
    /// a special button pressed twice and so on is gone when a level starts
    cheats: Vec<Cheat>,
}

#[derive(Default, Clone)]
struct Cheat {
    pos: usize,
    extra: Vec<u8>,
}

impl Default for Input {
    fn default() -> Self {
        Input {
            down: [false; 256], buttons: 0, mx: 0, my: 0, held: 0, clicks: Default::default(), weapon: 0, pause: false, save: None, turbo: 100,
            px: 320.0, py: 100.0, pointing: false, idle: 0, cheats: vec![Cheat::default(); CHEATS.len()],
        }
    }
}

impl Input {
    /// The mouse wheel chooses the next or the previous weapon.
    pub fn wheel(&mut self, d: i32) {
        self.weapon = d.signum();
    }
    /// A level starts: everything counts as released.
    pub fn release(&mut self) {
        self.down = [false; 256];
        self.buttons = 0;
        (self.mx, self.my) = (0, 0);
        self.pause = false;
        self.save = None;
    }
}

const ORDER: [usize; 9] = [WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG];

impl App {
    /// Gives a report to the first one that uses it (§2.2).
    pub fn event(&mut self, e: Event) {
        if self.no_input {
            return;
        }
        if self.menu_event(e) {
            return;
        }
        let level = self.g.phase == Phase::Level;
        if level {
            if let Event::Down(k) = e {
                if k == self.set.key("key_spy") && k != 0 && (self.g.deathmatch == 0 || self.g.demo.single) {
                    loop {
                        self.g.displayplayer = (self.g.displayplayer + 1) % 4;
                        if self.g.playeringame[self.g.displayplayer] || self.g.displayplayer == self.g.consoleplayer {
                            break;
                        }
                    }
                    return;
                }
                if k == self.set.key("key_view") && k != 0 && !self.hud.chat {
                    self.view = (self.view + 1) % 4;
                    self.views.jump = true;
                    return;
                }
            }
        }
        let title = self.g.demo.playing || self.g.phase == Phase::Title;
        if title && self.g.pending == Pending::None && (!self.g.demo.single || self.g.demo.timed) {
            if matches!(e, Event::Down(_)) || matches!(e, Event::Mouse(b, _, _) if b != 0) {
                self.open_menu();
            }
            return;
        }
        if level {
            if let Event::Down(k) = e {
                let (sh, alt) = (self.shift, self.alt);
                if self.hud.key(&mut self.g, k, k == key::ENTER, k == key::BACK, sh, alt) {
                    return;
                }
                self.cheat_key(k);
                if self.automap_key(k) {
                    return;
                }
            }
            if let Event::Up(k) = e {
                if self.g.automap_open {
                    if let Some(a) = am_key(k) {
                        self.am.key_up(a);
                    }
                }
            }
        }
        if self.g.phase == Phase::Finale && self.g.fin.stage == flow::FinStage::Cast {
            if let Event::Down(_) = e {
                self.g.cast_key();
                return;
            }
        }
        match e {
            Event::Down(k) if k == self.set.key("key_pause") => self.input.pause = true,
            Event::Down(k) if k == self.set.key("key_demo_quit") && self.g.demo.recording => self.g.demo.stop = true,
            Event::Down(k) => {
                self.input.down[k as usize] = k != 0;
                if k != 0 && k == self.set.key("key_prevweapon") {
                    self.input.weapon = -1;
                } else if k != 0 && k == self.set.key("key_nextweapon") {
                    self.input.weapon = 1;
                }
            }
            Event::Up(k) => self.input.down[k as usize] = false,
            Event::Mouse(b, dx, dy) => {
                if self.set.num("use_mouse") == 0 {
                    return;
                }
                let new = b & !self.input.buttons;
                for (n, w) in [("mouseb_prevweapon", -1), ("mouseb_nextweapon", 1)] {
                    let k = self.set.num(n);
                    if k >= 0 && new >> k & 1 != 0 {
                        self.input.weapon = w;
                    }
                }
                let s = self.set.num("mouse_sensitivity") + 5;
                let i = &mut self.input;
                i.buttons = b;
                i.mx = dx * s / 10;
                i.my = dy * s / 10;
                if level && self.view >= 2 && (dx != 0 || dy != 0 || new != 0) {
                    i.pointing = true;
                    i.idle = 0;
                    i.px = (i.px + dx as f32 * s as f32 / 10.0).clamp(0.0, 639.0);
                    i.py = (i.py - dy as f32 * s as f32 / 10.0).clamp(0.0, 335.0);
                }
            }
        }
    }

    fn automap_key(&mut self, k: u8) -> bool {
        use super::automap::AmKey;
        if !self.g.automap_open {
            if k == key::TAB {
                self.am.open(&mut self.g);
                self.status.full = true;
                return true;
            }
            return false;
        }
        if k == key::TAB {
            self.am.cheat_key(&self.g, k);
            self.am.overview = false;
            self.g.automap_open = false;
            self.am.hides = false;
            self.am_closed();
            return true;
        }
        self.am.key(&mut self.g, am_key(k).unwrap_or(AmKey::Char(k)), k)
    }
    /// The map was closed: the cheats get a key with the code 0.
    pub fn am_closed(&mut self) {
        self.am.was_open = false;
        self.cheat_key(0);
    }

    // ---- cheats ----

    pub fn cheat_key(&mut self, k: u8) {
        if self.g.netgame {
            return;
        }
        let nightmare = self.g.skill == 4;
        let first = |a: &mut App, l: &[usize]| {
            for &i in l {
                if a.cheat_step(i, k) {
                    break;
                }
            }
        };
        if !nightmare {
            let clip = if self.g.doom2() { 6 } else { 5 };
            first(self, &[2, 4, 3, 0, clip]);
            for i in 7..13 {
                self.cheat_step(i, k);
            }
            first(self, &[13, 1, 15]);
        }
        first(self, &[14]);
    }
    fn cheat_step(&mut self, i: usize, k: u8) -> bool {
        let Some(code) = self.g.pat.cheats[i].clone() else { return false };
        let more = if i == 0 || i == 14 { 2 } else { 0 };
        let c = &mut self.input.cheats[i];
        if c.pos < code.len() {
            c.pos = if code[c.pos] == k { c.pos + 1 } else { 0 };
        } else {
            c.extra.push(k);
        }
        if c.pos < code.len() || code.is_empty() || c.extra.len() < more {
            return false;
        }
        let x = std::mem::take(&mut c.extra);
        c.pos = 0;
        self.cheat(i, &x);
        true
    }
    fn cheat(&mut self, i: usize, x: &[u8]) {
        let g = &mut self.g;
        let n = g.consoleplayer;
        let digit = |k: usize| x[k] as i32 - b'0' as i32;
        let msg = match i {
            0 => {
                let (a, b) = (digit(0), digit(1));
                let base = |n: &str| tables::MUSIC.iter().position(|m| *m == n).unwrap() as i32;
                let (num, ok) = if g.doom2() || g.version < Version::Ultimate {
                    (base("runnin") + 10 * a + b - 1, 10 * a + b <= 35)
                } else {
                    (base("e1m1") + 9 * (a - 1) + b - 1, 9 * (a - 1) + b - 1 <= 31)
                };
                if ok {
                    g.change_music(num, true);
                }
                g.text(if ok { "cheat music" } else { "cheat no such music" })
            }
            1 => {
                g.players[n].owned[WP_CHAINSAW] = true;
                g.players[n].powers[PW_INVULN] = 1;
                g.text("cheat chainsaw")
            }
            2 => {
                let p = &mut g.players[n];
                p.cheats ^= CF_GODMODE;
                let on = p.cheats & CF_GODMODE != 0;
                if on {
                    p.health = 100;
                    let m = p.mo;
                    g.mo[m].health = 100;
                }
                g.text(if on { "cheat god mode on" } else { "cheat god mode off" })
            }
            3 | 4 => {
                let p = &mut g.players[n];
                p.armorpoints = 200;
                p.armortype = 2;
                p.owned = [true; 9];
                // all weapons use one tank; the other kinds of ammo stay at 0
                p.ammo[0] = p.maxammo[0];
                if i == 3 {
                    p.cards = [true; 6];
                }
                g.text(if i == 3 { "cheat weapons and keys" } else { "cheat weapons" })
            }
            5 | 6 => {
                let p = &mut g.players[n];
                p.cheats ^= CF_NOCLIP;
                let on = p.cheats & CF_NOCLIP != 0;
                g.text(if on { "cheat no clipping on" } else { "cheat no clipping off" })
            }
            7..=12 => {
                let w = i - 7;
                if g.players[n].powers[w] == 0 {
                    g.give_power(n, w);
                } else {
                    g.players[n].powers[w] = if w == PW_STRENGTH { 0 } else { 1 };
                }
                g.text("cheat power-up toggled")
            }
            13 => g.text("cheat power-up list"),
            15 => {
                let o = &g.mo[g.players[n].mo];
                format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", o.angle, o.x, o.y)
            }
            _ => {
                let (ep, map) = if g.doom2() { (1, digit(0) * 10 + digit(1)) } else { (digit(0), digit(1)) };
                let ok = if g.doom2() { (1..=40).contains(&map) } else { (1..=if g.version >= Version::Ultimate { 4 } else { 3 }).contains(&ep) && (1..=9).contains(&map) };
                if !ok {
                    return;
                }
                let t = g.text("cheat changing level");
                g.players[n].message = Some(t);
                g.new_game_later(g.skill, ep, map);
                return;
            }
        };
        g.players[n].message = Some(msg);
    }

    // ---- commands ----

    fn held(&self, keys: &[&str], button: &str) -> bool {
        keys.iter().any(|k| self.input.down[self.set.key(k) as usize]) || (!button.is_empty() && self.button(button))
    }
    fn button(&self, n: &str) -> bool {
        let b = self.set.num(n);
        (0..32).contains(&b) && self.input.buttons >> b & 1 != 0
    }

    /// Makes the command for the next tic (§2.5).
    pub fn make_command(&mut self) -> Cmd {
        let mut cmd = Cmd::default();
        let speed = |v: i32| v * self.input.turbo / 100;
        let (fwd, side) = ([speed(25), speed(50)], [speed(24), speed(40)]);
        let run = (self.held(&["key_speed"], "mouseb_speed") || self.set.num("joyb_speed") >= 20) as usize;
        let strafe = self.held(&["key_strafe"], "mouseb_strafe");
        let above = self.view >= 2 && self.g.phase == Phase::Level && self.g.displayplayer == self.g.consoleplayer;
        let (right, left) = (self.held(&["key_right"], "mouseb_turnright"), self.held(&["key_left"], "mouseb_turnleft"));
        let (mut f, mut s, mut t) = (0i32, 0i32, 0i32);
        if right || left {
            self.input.held += 1;
        } else {
            self.input.held = 0;
        }
        if above {
            (f, s, t) = self.steer(run, strafe);
        } else {
            let turn = if self.input.held < 6 { 320 } else { [640, 1280][run] };
            for (on, d) in [(right, 1), (left, -1)] {
                if on {
                    if strafe { s += d * side[run] } else { t -= d * turn }
                }
            }
            if self.held(&["key_up"], "") {
                f += fwd[run];
            }
            if self.held(&["key_down"], "") {
                f -= fwd[run];
            }
            if self.held(&["key_straferight"], "mouseb_straferight") {
                s += side[run];
            }
            if self.held(&["key_strafeleft"], "mouseb_strafeleft") {
                s -= side[run];
            }
        }
        cmd.chat = self.hud.next_letter();
        if self.held(&["key_fire"], "mouseb_fire") {
            cmd.buttons |= BT_ATTACK;
        }
        if self.held(&["key_dive"], "mouseb_dive") {
            cmd.buttons |= BT_DIVE;
        }
        if self.held(&["key_use"], "mouseb_use") {
            cmd.buttons |= BT_USE;
            self.input.clicks[0].count = 0;
        }
        let g = &self.g;
        if self.input.weapon != 0 && g.phase == Phase::Level {
            let p = &g.players[g.consoleplayer];
            let cur = if p.pending == WP_NOCHANGE { p.ready } else { p.pending };
            let can = |w: usize| {
                g.has_weapon(g.consoleplayer, w)
                    && !(w == WP_SUPERSHOTGUN && !g.doom2())
                    && !((w == WP_PLASMA || w == WP_BFG) && g.edition == Edition::Shareware)
                    && !(w == WP_FIST && p.owned[WP_CHAINSAW] && p.powers[PW_STRENGTH] == 0)
            };
            let start = ORDER.iter().position(|w| *w == cur).unwrap_or(0);
            let mut i = start;
            loop {
                i = (i as i32 + self.input.weapon).rem_euclid(9) as usize;
                if i == start || can(ORDER[i]) {
                    break;
                }
            }
            let n = match ORDER[i] {
                WP_CHAINSAW => 0,
                WP_SUPERSHOTGUN => 2,
                w => w as u8,
            };
            cmd.buttons |= BT_CHANGE | n << 3;
        } else if let Some(n) = (1..=8).find(|n| self.held(&[&format!("key_weapon{n}")], "")) {
            cmd.buttons |= BT_CHANGE | (n as u8 - 1) << 3;
        }
        self.input.weapon = 0;
        if !above {
            if self.button("mouseb_forward") {
                f += fwd[run];
            }
            if self.button("mouseb_backward") {
                f -= fwd[run];
            }
            if self.set.num("dclick_use") != 0 {
                for (i, n) in ["mouseb_forward", "mouseb_strafe"].iter().enumerate() {
                    let b = self.button(n);
                    let c = &mut self.input.clicks[i];
                    if b != c.state && c.time > 1 {
                        c.state = b;
                        if b {
                            c.count += 1;
                        }
                        if c.count == 2 {
                            cmd.buttons |= BT_USE;
                            c.count = 0;
                        } else {
                            c.time = 0;
                        }
                    } else {
                        c.time += 1;
                        if c.time > 20 {
                            c.count = 0;
                            c.state = false;
                        }
                    }
                }
            }
            f += self.input.my;
            if strafe {
                s += self.input.mx * 2;
            } else {
                t -= self.input.mx * 8;
            }
        }
        (self.input.mx, self.input.my) = (0, 0);
        cmd.forward = f.clamp(-fwd[1], fwd[1]) as i8;
        cmd.side = s.clamp(-fwd[1], fwd[1]) as i8;
        cmd.turn = t as i16;
        if self.input.pause {
            self.input.pause = false;
            cmd.buttons = BT_SPECIAL | 1;
        }
        if let Some(n) = self.input.save.take() {
            cmd.buttons = BT_SPECIAL | 2 | (n as u8) << 2;
        }
        if self.g.demo.recording || self.g.opt.shorttics {
            if above {
                self.g.demo.turnrest = 0;
            }
            cmd.turn = self.g.round_turn(cmd.turn);
            if above {
                self.g.demo.turnrest = 0;
            }
        }
        self.input.idle += 1;
        cmd
    }

    /// Controls of views 2 and 3 (§4 of the views).
    fn steer(&mut self, run: usize, strafe: bool) -> (i32, i32, i32) {
        let d = |k: u8| self.input.down[k as usize];
        let right = self.held(&["key_right", "key_straferight"], "mouseb_straferight") || d(b'd');
        let left = self.held(&["key_left", "key_strafeleft"], "mouseb_strafeleft") || d(b'a');
        let up = self.held(&["key_up"], "") || d(b'w');
        let down = self.held(&["key_down"], "") || d(b's');
        let (x, y) = (right as i32 - left as i32, up as i32 - down as i32);
        if self.held(&["key_fire"], "") && self.input.pointing && self.input.idle >= 70 {
            self.input.pointing = false;
        }
        let o = &self.g.mo[self.g.players[self.g.consoleplayer].mo];
        let now = o.angle;
        let turns = std::f64::consts::PI / 2147483648.0;
        let north = if self.view == 2 && !self.g.automap_open { 0.0 } else { 45.0f64 };
        // degrees on the map: up is 45 or 90, right is 90 less
        let way = (x != 0 || y != 0).then(|| ((y as f64).atan2(x as f64).to_degrees() - 45.0 + north).to_radians());
        let to_angle = |a: f64| (a / turns).round() as i64 as u32;
        let mut want = now;
        if self.input.pointing {
            let (tx, ty) = self.pointed();
            let (dx, dy) = (tx - fl(o.x), ty - fl(o.y));
            if dx * dx + dy * dy >= 256.0 {
                want = to_angle((dy as f64).atan2(dx as f64));
            }
        } else if let (Some(a), false) = (way, strafe) {
            want = to_angle(a);
        }
        let mut turn = (want.wrapping_sub(now).wrapping_add(0x8000) >> 16) as i16;
        if self.g.demo.recording || self.g.opt.shorttics {
            turn = (turn.wrapping_add(128) as u16 & 0xFF00) as i16;
        }
        let (mut f, mut s) = (0, 0);
        if let Some(a) = way {
            let size = ([25, 50][run] * self.input.turbo / 100) as f64;
            let face = now.wrapping_add((turn as i32 as u32) << 16) as f64 * turns;
            f = (size * (a - face).cos()).round() as i32;
            let most = 40 * self.input.turbo / 100;
            s = ((size * (face - a).sin()).round() as i32).clamp(-most, most);
        }
        (f, s, turn as i32)
    }

    /// The point on the map at which the pointer aims.
    fn pointed(&self) -> (f32, f32) {
        let g = &self.g;
        let o = &g.mo[g.players[g.consoleplayer].mo];
        let i = self.input.py as usize * crate::draw::big::BW + self.input.px as usize;
        let w = self.big.who[i.min(self.big.who.len() - 1)];
        if w != NONE && w != g.players[g.consoleplayer].mo && w < g.mo.len() && !g.mo[w].removed && g.mo[w].flags & MF_SHOOTABLE != 0 && g.mo[w].health > 0 {
            return (fl(g.mo[w].x), fl(g.mo[w].y));
        }
        let z = self.zoom();
        let (a, b) = ((self.input.px + 0.5 - 320.0) / z, (168.0 - self.input.py - 0.5) / z);
        let (e, n) = if self.view == 2 {
            let b = b - (fl(o.floorz) - self.views.center) * 0.75;
            (0.8 * a + 1.6 * b, 1.6 * b - 0.8 * a)
        } else {
            (a / 0.75, b / 0.75)
        };
        (fl(o.x) + e, fl(o.y) + n)
    }
}

fn am_key(k: u8) -> Option<super::automap::AmKey> {
    use super::automap::AmKey::*;
    Some(match k {
        key::RIGHT => Right,
        key::LEFT => Left,
        key::UP => Up,
        key::DOWN => Down,
        b'=' => In,
        b'-' => Out,
        _ => return None,
    })
}
