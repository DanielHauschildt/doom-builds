// Keyboard/mouse input and command building (chapter 01 §2). Keys are DOS scan codes (chapter 01 §8.1).
use crate::defs::*;
use crate::game::G;

pub const K_ESC: u8 = 1;
pub const K_MINUS: u8 = 12;
pub const K_EQUALS: u8 = 13;
pub const K_BACKSPACE: u8 = 14;
pub const K_TAB: u8 = 15;
pub const K_ENTER: u8 = 28;
pub const K_CTRL: u8 = 29;
pub const K_SHIFT: u8 = 54;
pub const K_ALT: u8 = 56;
pub const K_SPACE: u8 = 57;
pub const K_F1: u8 = 59;
pub const K_PAUSE: u8 = 69;
pub const K_UP: u8 = 72;
pub const K_LEFT: u8 = 75;
pub const K_RIGHT: u8 = 77;
pub const K_DOWN: u8 = 80;
pub const K_F11: u8 = 87;
pub const K_F12: u8 = 88;

/// Character of a scan code (lower case), 0 if none.
pub fn sc_char(sc: u8) -> u8 {
    const ROW: &[(u8, &[u8])] = &[
        (2, b"1234567890-="),
        (16, b"qwertyuiop[]"),
        (30, b"asdfghjkl;'`"),
        (43, b"\\zxcvbnm,./"),
    ];
    if sc == K_SPACE {
        return b' ';
    }
    for &(s, chars) in ROW {
        if sc >= s && ((sc - s) as usize) < chars.len() {
            return chars[(sc - s) as usize];
        }
    }
    0
}

#[derive(Clone, Copy, Debug)]
pub enum Event {
    KeyDown(u8),
    KeyUp(u8),
    Mouse { buttons: u8, dx: i32, dy: i32 },
}

pub struct InputState {
    pub held: [bool; 256],
    pub mousebuttons: [bool; 8],
    pub mousex: i32,
    pub mousey: i32,
    pub turnheld: i32,
    pub events: std::collections::VecDeque<Event>,
    pub forwardmove: [i32; 2],
    pub sidemove: [i32; 2],
    pub sendpause: bool,
    pub sendsave: bool,
    pub savegameslot: i32,
    pub dclicktime: i32,
    pub dclickstate: bool,
    pub dclicks: i32,
    pub dclicktime2: i32,
    pub dclickstate2: bool,
    pub dclicks2: i32,
    pub next_weapon: i32,
    // settings
    pub key_right: u8,
    pub key_left: u8,
    pub key_up: u8,
    pub key_down: u8,
    pub key_strafeleft: u8,
    pub key_straferight: u8,
    pub key_fire: u8,
    pub key_use: u8,
    pub key_strafe: u8,
    pub key_speed: u8,
    pub key_demo_quit: u8,
    pub key_pause: u8,
    pub key_weapons: [u8; 8],
    pub use_mouse: bool,
    pub mouseb_fire: i32,
    pub mouseb_strafe: i32,
    pub mouseb_forward: i32,
    pub mouse_sensitivity: i32,
    pub joyb_speed: i32,
    pub dclick_use: bool,
}

impl InputState {
    pub fn new() -> Self {
        InputState {
            held: [false; 256],
            mousebuttons: [false; 8],
            mousex: 0,
            mousey: 0,
            turnheld: 0,
            events: Default::default(),
            forwardmove: [0x19, 0x32],
            sidemove: [0x18, 0x28],
            sendpause: false,
            sendsave: false,
            savegameslot: 0,
            dclicktime: 0,
            dclickstate: false,
            dclicks: 0,
            dclicktime2: 0,
            dclickstate2: false,
            dclicks2: 0,
            next_weapon: 0,
            key_right: K_RIGHT,
            key_left: K_LEFT,
            key_up: K_UP,
            key_down: K_DOWN,
            key_strafeleft: 51,
            key_straferight: 52,
            key_fire: K_CTRL,
            key_use: K_SPACE,
            key_strafe: K_ALT,
            key_speed: K_SHIFT,
            key_demo_quit: 16,
            key_pause: K_PAUSE,
            key_weapons: [2, 3, 4, 5, 6, 7, 8, 9],
            use_mouse: true,
            mouseb_fire: 0,
            mouseb_strafe: 1,
            mouseb_forward: 2,
            mouse_sensitivity: 5,
            joyb_speed: 2,
            dclick_use: true,
        }
    }
    fn mb(&self, b: i32) -> bool {
        (0..8).contains(&b) && self.mousebuttons[b as usize]
    }
}

pub fn set_turbo(g: &mut G, scale: i32) {
    g.inp.forwardmove[0] = 0x19 * scale / 100;
    g.inp.forwardmove[1] = 0x32 * scale / 100;
    g.inp.sidemove[0] = 0x18 * scale / 100;
    g.inp.sidemove[1] = 0x28 * scale / 100;
}

pub fn key_held(g: &G, key: u8) -> bool {
    if key == b'q' {
        return g.inp.held[g.inp.key_demo_quit as usize];
    }
    g.inp.held[key as usize]
}

pub fn clear_input(g: &mut G) {
    let i = &mut g.inp;
    i.held = [false; 256];
    i.mousebuttons = [false; 8];
    i.mousex = 0;
    i.mousey = 0;
    i.sendpause = false;
    i.sendsave = false;
    i.dclicktime = 0;
    i.dclickstate = false;
    i.dclicks = 0;
    i.dclicktime2 = 0;
    i.dclickstate2 = false;
    i.dclicks2 = 0;
    i.turnheld = 0;
}

/// G_Responder's part for the player's controls.
pub fn player_responder(g: &mut G, ev: Event) {
    match ev {
        Event::KeyDown(k) => {
            if k == g.inp.key_pause {
                g.inp.sendpause = true;
            } else {
                g.inp.held[k as usize] = true;
            }
        }
        Event::KeyUp(k) => g.inp.held[k as usize] = false,
        Event::Mouse { buttons, dx, dy } => {
            for b in 0..8 {
                g.inp.mousebuttons[b] = buttons & (1 << b) != 0;
            }
            let s = g.inp.mouse_sensitivity + 5;
            g.inp.mousex = dx * s / 10;
            g.inp.mousey = dy * s / 10;
        }
    }
}

const WEAPON_ORDER: [(i32, i32); 9] = [
    (WP_FIST, WP_FIST),
    (WP_CHAINSAW, WP_FIST),
    (WP_PISTOL, WP_PISTOL),
    (WP_SHOTGUN, WP_SHOTGUN),
    (WP_SUPERSHOTGUN, WP_SHOTGUN),
    (WP_CHAINGUN, WP_CHAINGUN),
    (WP_MISSILE, WP_MISSILE),
    (WP_PLASMA, WP_PLASMA),
    (WP_BFG, WP_BFG),
];

fn weapon_selectable(g: &G, w: i32) -> bool {
    let p = &g.players[g.consoleplayer];
    if w == WP_SUPERSHOTGUN && !g.commercial {
        return false;
    }
    if (w == WP_PLASMA || w == WP_BFG) && g.gamemode == GameMode::Shareware {
        return false;
    }
    if w == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && p.powers[PW_STRENGTH] == 0 {
        return false;
    }
    p.weaponowned[w as usize]
}

fn next_weapon(g: &G, dir: i32) -> i32 {
    let p = &g.players[g.consoleplayer];
    let cur = if p.pendingweapon == WP_NOCHANGE { p.readyweapon } else { p.pendingweapon };
    let start = WEAPON_ORDER.iter().position(|w| w.0 == cur).unwrap_or(0) as i32;
    let mut i = start;
    loop {
        i = (i + dir).rem_euclid(9);
        if i == start || weapon_selectable(g, WEAPON_ORDER[i as usize].0) {
            break;
        }
    }
    WEAPON_ORDER[i as usize].1
}

/// G_BuildTiccmd (chapter 01 §2.5).
pub fn build_ticcmd(g: &mut G) -> Ticcmd {
    let mut cmd = Ticcmd::default();
    let ticdup = g.ticdup.max(1);
    let i = &g.inp;
    let h = |k: u8| i.held[k as usize];
    let strafe = h(i.key_strafe) || i.mb(i.mouseb_strafe);
    let speed = (h(i.key_speed) || i.joyb_speed >= 20) as usize;
    let mut forward = 0i32;
    let mut side = 0i32;
    let turning = h(i.key_right) || h(i.key_left);
    let turnheld = if turning { i.turnheld + ticdup } else { 0 };
    let tspeed = if turnheld < 6 { 2 } else { speed };
    let angleturn = [640, 1280, 320];
    let mut turn = 0i32;
    if strafe {
        if h(i.key_right) {
            side += i.sidemove[speed];
        }
        if h(i.key_left) {
            side -= i.sidemove[speed];
        }
    } else {
        if h(i.key_right) {
            turn -= angleturn[tspeed];
        }
        if h(i.key_left) {
            turn += angleturn[tspeed];
        }
    }
    if h(i.key_up) {
        forward += i.forwardmove[speed];
    }
    if h(i.key_down) {
        forward -= i.forwardmove[speed];
    }
    if h(i.key_straferight) {
        side += i.sidemove[speed];
    }
    if h(i.key_strafeleft) {
        side -= i.sidemove[speed];
    }
    if h(i.key_fire) || i.mb(i.mouseb_fire) {
        cmd.buttons |= BT_ATTACK;
    }
    let mut dclicks = i.dclicks;
    if h(i.key_use) {
        cmd.buttons |= BT_USE;
        dclicks = 0;
    }
    let mut weapon_change = None;
    if i.next_weapon != 0 && g.gamestate == GameState::Level {
        weapon_change = Some(next_weapon(g, i.next_weapon));
    } else {
        for (n, &k) in i.key_weapons.iter().enumerate() {
            if h(k) {
                weapon_change = Some(n as i32);
                break;
            }
        }
    }
    if let Some(w) = weapon_change {
        cmd.buttons |= BT_CHANGE;
        cmd.buttons |= (w << BT_WEAPONSHIFT) as u8;
    }
    if i.mb(i.mouseb_forward) {
        forward += i.forwardmove[speed];
    }
    let (mousex, mousey) = (i.mousex, i.mousey);
    let dclick_use = i.dclick_use;
    let fwd_down = i.mb(i.mouseb_forward);
    let str_down = i.mb(i.mouseb_strafe);
    let sendpause = i.sendpause;
    let sendsave = i.sendsave;
    let slot = i.savegameslot;
    let maxmove = i.forwardmove[1];
    let inp = &mut g.inp;
    inp.turnheld = turnheld;
    inp.dclicks = dclicks;
    inp.next_weapon = 0;
    if dclick_use {
        if fwd_down != inp.dclickstate && inp.dclicktime > 1 {
            inp.dclickstate = fwd_down;
            if fwd_down {
                inp.dclicks += 1;
            }
            if inp.dclicks == 2 {
                cmd.buttons |= BT_USE;
                inp.dclicks = 0;
            } else {
                inp.dclicktime = 0;
            }
        } else {
            inp.dclicktime += ticdup;
            if inp.dclicktime > 20 {
                inp.dclicks = 0;
                inp.dclickstate = false;
            }
        }
        if str_down != inp.dclickstate2 && inp.dclicktime2 > 1 {
            inp.dclickstate2 = str_down;
            if str_down {
                inp.dclicks2 += 1;
            }
            if inp.dclicks2 == 2 {
                cmd.buttons |= BT_USE;
                inp.dclicks2 = 0;
            } else {
                inp.dclicktime2 = 0;
            }
        } else {
            inp.dclicktime2 += ticdup;
            if inp.dclicktime2 > 20 {
                inp.dclicks2 = 0;
                inp.dclickstate2 = false;
            }
        }
    }
    forward += mousey;
    if strafe {
        side += mousex * 2;
    } else {
        turn -= mousex * 8;
    }
    inp.mousex = 0;
    inp.mousey = 0;
    forward = forward.clamp(-maxmove, maxmove);
    side = side.clamp(-maxmove, maxmove);
    cmd.forwardmove = forward as i8;
    cmd.sidemove = side as i8;
    cmd.angleturn = turn as i16;
    if sendpause {
        inp.sendpause = false;
        cmd.buttons = BT_SPECIAL | BTS_PAUSE;
    }
    if sendsave {
        inp.sendsave = false;
        cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((slot as u8) << BTS_SAVESHIFT);
    }
    if g.demorecording && !g.longtics {
        let carry = g.record_turn_carry;
        let desired = cmd.angleturn.wrapping_add(carry);
        let rounded = (desired as i32 + 128) & 0xff00;
        cmd.angleturn = rounded as i16;
        g.record_turn_carry = desired.wrapping_sub(rounded as i16);
    }
    cmd
}

/// Read the settings file (chapter 01 §8).
pub fn load_config(g: &mut G, text: &str) {
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let (name, val) = match (it.next(), it.next()) {
            (Some(n), Some(v)) => (n, v.trim_matches('"')),
            _ => continue,
        };
        let num = if let Some(h) = val.strip_prefix("0x") {
            i64::from_str_radix(h, 16).ok()
        } else if val.len() > 1 && val.starts_with('0') {
            i64::from_str_radix(&val[1..], 8).ok()
        } else {
            val.parse::<i64>().ok()
        };
        let Some(n) = num else { continue };
        let n = n as i32;
        let key = if (0..128).contains(&n) { n as u8 } else { 0 };
        let i = &mut g.inp;
        match name {
            "key_right" => i.key_right = key,
            "key_left" => i.key_left = key,
            "key_up" => i.key_up = key,
            "key_down" => i.key_down = key,
            "key_strafeleft" => i.key_strafeleft = key,
            "key_straferight" => i.key_straferight = key,
            "key_fire" => i.key_fire = key,
            "key_use" => i.key_use = key,
            "key_strafe" => i.key_strafe = key,
            "key_speed" => i.key_speed = key,
            "use_mouse" => i.use_mouse = n != 0,
            "mouseb_fire" => i.mouseb_fire = n,
            "mouseb_strafe" => i.mouseb_strafe = n,
            "mouseb_forward" => i.mouseb_forward = n,
            "mouse_sensitivity" => i.mouse_sensitivity = n,
            "joyb_speed" => i.joyb_speed = n,
            "dclick_use" => i.dclick_use = n != 0,
            "screenblocks" => g.screenblocks = n.clamp(3, 11),
            "detaillevel" => g.detaillevel = n.clamp(0, 1),
            "usegamma" => g.usegamma = n.clamp(0, 4),
            "show_messages" => g.showmessages = n != 0,
            "sfx_volume" => g.snd_sfxvolume = n.clamp(0, 15),
            _ => {}
        }
    }
}
