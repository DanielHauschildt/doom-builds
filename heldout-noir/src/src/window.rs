//! Interactive front end: SDL2 window, keyboard, sound queue (spec 01 §2, §4).
use crate::display::Display;
use crate::fatal;
use crate::game::*;
use crate::menu::*;
use crate::video::{SH, SW};
use sdl2::event::{Event, WindowEvent};
use sdl2::keyboard::Keycode;
use std::time::{Duration, Instant};

const K_STRAFE: i32 = 0x80 + 0x38;
const K_SPEED: i32 = 0x80 + 0x36;
const K_FIRE: i32 = 0x80 + 0x1D;
const K_PAUSE: i32 = 0xFF;

fn keycode(k: Keycode) -> Option<i32> {
    Some(match k {
        Keycode::RIGHT => 0xAE,
        Keycode::LEFT => 0xAC,
        Keycode::UP => 0xAD,
        Keycode::DOWN => 0xAF,
        Keycode::ESCAPE => KEY_ESC,
        Keycode::RETURN | Keycode::KP_ENTER => KEY_ENTER,
        Keycode::TAB => 9,
        Keycode::BACKSPACE => KEY_BACK,
        Keycode::PAUSE => K_PAUSE,
        Keycode::EQUALS | Keycode::KP_PLUS => 0x3D,
        Keycode::MINUS | Keycode::KP_MINUS => 0x2D,
        Keycode::LSHIFT | Keycode::RSHIFT => K_SPEED,
        Keycode::LCTRL | Keycode::RCTRL => K_FIRE,
        Keycode::LALT | Keycode::RALT => K_STRAFE,
        Keycode::F11 => KEY_F11,
        Keycode::F12 => KEY_F12,
        k => {
            let v = k.into_i32();
            let f1 = Keycode::F1.into_i32();
            if (f1..f1 + 10).contains(&v) {
                KEY_F1 + v - f1
            } else if (32..127).contains(&v) {
                v
            } else {
                return None;
            }
        }
    })
}

/// Keyboard part of G_BuildTiccmd.
pub struct Keys {
    down: [bool; 256],
    turnheld: i32,
    sendpause: bool,
    typed: String,
}
impl Keys {
    pub fn new() -> Keys {
        Keys { down: [false; 256], turnheld: 0, sendpause: false, typed: String::new() }
    }
    fn build(&mut self) -> Ticcmd {
        let d = |k: i32| self.down[k as usize];
        let speed = d(K_SPEED) as usize;
        let (right, left) = (d(0xAE) as i32, d(0xAC) as i32);
        self.turnheld = if right + left != 0 { self.turnheld + 1 } else { 0 };
        let turn = [640, 1280, 320][if self.turnheld < 6 { 2 } else { speed }];
        let side = [0x18, 0x28][speed];
        let mut c = Ticcmd::default();
        let mut s = (d('.' as i32) as i32 - d(',' as i32) as i32) * side;
        if d(K_STRAFE) {
            s += (right - left) * side;
        } else {
            c.angleturn = ((left - right) * turn) as i16;
        }
        c.side = s.clamp(-0x32, 0x32) as i8;
        c.forward = ((d(0xAD) as i32 - d(0xAF) as i32) * [0x19, 0x32][speed]) as i8;
        if d(K_FIRE) {
            c.buttons |= BT_ATTACK;
        }
        if d(' ' as i32) {
            c.buttons |= BT_USE;
        }
        if let Some(i) = (0..8).find(|&i| d('1' as i32 + i)) {
            c.buttons |= BT_CHANGE | ((i as u8) << 3);
        }
        if std::mem::take(&mut self.sendpause) {
            c.buttons = BT_SPECIAL | 1;
        }
        c
    }

    /// M_Responder, then G_Responder.
    pub fn event(&mut self, g: &mut Game, d: &mut Display, menu: &mut Menu, k: i32, down: bool) {
        if down && menu.key(g, d, k) {
            return;
        }
        let level = g.gamestate == GameState::Level;
        if down && level && k == KEY_F12 && (g.singledemo || g.deathmatch == 0) {
            loop {
                g.displayplayer = (g.displayplayer + 1) % 4;
                if g.playeringame[g.displayplayer] || g.displayplayer == g.consoleplayer {
                    return;
                }
            }
        }
        if g.gameaction == GameAction::Nothing && !g.singledemo && (g.demoplayback || g.gamestate == GameState::DemoScreen) {
            if down {
                menu.open(g);
            }
            return;
        }
        if level {
            if down && k == KEY_ENTER {
                g.hu_refresh();
                return;
            }
            if down && (32..127).contains(&k) {
                self.typed.push(k as u8 as char);
                if g.cheat(&self.typed) {
                    self.typed.clear();
                } else if self.typed.len() > 32 {
                    self.typed.remove(0);
                }
            }
            if g.am_key(k, down) {
                return;
            }
        }
        if g.gamestate == GameState::Finale && down && g.f_key() {
            return;
        }
        if k == K_PAUSE {
            self.sendpause |= down;
        } else {
            self.down[k as usize] = down;
        }
    }
}

impl Game {
    /// Cheats of 10 §10.1.11, matched on the end of the typed text.
    fn cheat(&mut self, typed: &str) -> bool {
        let c = self.consoleplayer;
        let params = |pre: &str| -> Option<(i32, i32)> {
            let t = typed.as_bytes();
            let at = t.len().checked_sub(2)?;
            if typed[..at].ends_with(pre) { Some((t[at] as i32 - 48, t[at + 1] as i32 - 48)) } else { None }
        };
        if self.automapactive && typed.ends_with("iddt") && self.deathmatch == 0 {
            self.am_cheat();
            return true;
        }
        if let Some((x, y)) = params("idclev") {
            let (ep, map) = if self.commercial() { (1, x * 10 + y) } else { (x, y) };
            let ok = match self.gamemode {
                GameMode::Commercial => map <= 32,
                GameMode::Retail => ep <= 4 && map <= 9,
                GameMode::Registered => ep <= 3 && map <= 9,
                GameMode::Shareware => ep <= 1 && map <= 9,
            };
            if ok && ep >= 1 && map >= 1 {
                self.players[c].message = Some(self.text("STSTR_CLEV"));
                self.g_deferred_init_new(self.gameskill, ep, map);
            }
            return true;
        }
        if self.netgame {
            return false;
        }
        let p = &mut self.players[c];
        let msg = if typed.ends_with("iddqd") {
            p.cheats ^= CF_GODMODE;
            if p.cheats & CF_GODMODE != 0 {
                p.health = 100;
                self.mo[p.mo].health = 100;
                "STSTR_DQDON"
            } else {
                "STSTR_DQDOFF"
            }
        } else if typed.ends_with("idfa") || typed.ends_with("idkfa") {
            p.armorpoints = 200;
            p.armortype = 2;
            p.weaponowned = [true; 9];
            p.ammo = p.maxammo;
            if typed.ends_with("idkfa") {
                p.cards = [true; 6];
                "STSTR_KFAADDED"
            } else {
                "STSTR_FAADDED"
            }
        } else if typed.ends_with("idspispopd") || typed.ends_with("idclip") {
            p.cheats ^= CF_NOCLIP;
            if p.cheats & CF_NOCLIP != 0 { "STSTR_NCON" } else { "STSTR_NCOFF" }
        } else if typed.ends_with("idbehold") {
            self.players[c].message = Some(self.text("STSTR_BEHOLD"));
            return false; // a letter may follow
        } else if let Some(i) = "vsiral".chars().position(|l| typed.ends_with(&format!("idbehold{}", l))) {
            if p.powers[i] == 0 {
                self.p_give_power(c, i);
            } else {
                p.powers[i] = (i != PW_STRENGTH) as i32;
            }
            "STSTR_BEHOLDX"
        } else if typed.ends_with("idchoppers") {
            p.weaponowned[WP_CHAINSAW as usize] = true;
            p.powers[PW_INVULNERABILITY] = 1;
            "STSTR_CHOPPERS"
        } else if typed.ends_with("idmypos") {
            let m = &self.mo[p.mo];
            p.message = Some(format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x, m.y));
            return true;
        } else {
            return false;
        };
        self.players[c].message = Some(self.text(msg));
        true
    }
}

pub fn run(mut g: Game, mut d: Display, mut menu: Menu) {
    let chk = |e: String| -> ! { fatal(&format!("SDL: {}", e)) };
    let sdl = sdl2::init().unwrap_or_else(|e| chk(e));
    let vs = sdl.video().unwrap_or_else(|e| chk(e));
    let win = vs.window("DOOM noir", 960, 720).position_centered().resizable().build().unwrap_or_else(|e| chk(e.to_string()));
    let mut canvas = win.into_canvas().build().unwrap_or_else(|e| chk(e.to_string()));
    let _ = canvas.set_logical_size(960, 720);
    let tc = canvas.texture_creator();
    let mut tex = tc
        .create_texture_streaming(sdl2::pixels::PixelFormatEnum::RGB24, SW as u32, SH as u32)
        .unwrap_or_else(|e| chk(e.to_string()));
    let spec = sdl2::audio::AudioSpecDesired { freq: Some(crate::sound::RATE), channels: Some(2), samples: Some(512) };
    let queue = sdl.audio().and_then(|a| a.open_queue::<i16, _>(None, &spec));
    match &queue {
        Ok(q) => q.resume(),
        Err(e) => eprintln!("no sound: {}", e),
    }
    g.snd.enabled = queue.is_ok();
    let mut pump = sdl.event_pump().unwrap_or_else(|e| chk(e));
    let playpal = g.res.wad.lump("PLAYPAL").to_vec();
    let mut keys = Keys::new();
    let mut pcm = vec![];
    let start = Instant::now();
    let now = || (start.elapsed().as_millis() as i64 * 35 / 1000) as i64;
    let mut done = now();
    let mut melting = false;
    while !g.quit {
        for e in pump.poll_iter() {
            match e {
                Event::Quit { .. } => return,
                Event::KeyDown { keycode: Some(k), repeat: false, .. } => {
                    if let Some(k) = keycode(k) {
                        keys.event(&mut g, &mut d, &mut menu, k, true);
                    }
                }
                Event::KeyUp { keycode: Some(k), .. } => {
                    if let Some(k) = keycode(k) {
                        keys.event(&mut g, &mut d, &mut menu, k, false);
                    }
                }
                Event::Window { win_event: WindowEvent::FocusLost, .. } => keys.down = [false; 256],
                _ => {}
            }
        }
        let t = now();
        if t == done {
            std::thread::sleep(Duration::from_millis(2));
            continue;
        }
        let tics = (t - done).min(5);
        done = t;
        if melting {
            melting = !d.v.wipe_step(tics as i32);
        } else {
            for _ in 0..tics {
                g.localcmd = keys.build();
                if g.advancedemo {
                    g.d_do_advance_demo();
                }
                menu.ticker();
                g.g_ticker();
                if std::mem::take(&mut g.gamekeyclear) {
                    keys.down = [false; 256];
                }
                g.gametic += 1;
            }
            g.s_update_sounds();
            melting = d.draw(&mut g, Some(&menu));
        }
        if let Ok(q) = &queue {
            if q.size() < 315 * 4 * 4 {
                pcm.clear();
                g.snd.mix(315 * tics as usize, &mut pcm);
                let _ = q.queue_audio(&pcm);
            }
        }
        let pal = d.v.palette(&playpal);
        let shown = tex.with_lock(None, |buf, pitch| {
            for y in 0..SH {
                for x in 0..SW {
                    let c = d.v.screens[0][y * SW + x] as usize * 3;
                    buf[y * pitch + x * 3..y * pitch + x * 3 + 3].copy_from_slice(&pal[c..c + 3]);
                }
            }
        });
        if let Err(e) = shown.and_then(|_| {
            canvas.clear();
            canvas.copy(&tex, None, None)
        }) {
            chk(e)
        }
        canvas.present();
    }
}

/// Scripted key presses through the real event path, without a window.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menus_automap_cheats() {
        for iwad in ["freedoom1", "freedoom2"] {
            let Some(mut g) = crate::render::tests::game(iwad) else { return };
            let (mut d, mut m, mut k) = (Display::new(&g, 9, 0), Menu::new(9, 0), Keys::new());
            let dir = std::env::var("DUMP_KEYS").ok();
            let mut n = 0;
            g.d_start_title();
            let mut tic = |g: &mut Game, d: &mut Display, m: &mut Menu, k: &mut Keys, count: i32| {
                for _ in 0..count {
                    g.localcmd = k.build();
                    if g.advancedemo {
                        g.d_do_advance_demo();
                    }
                    m.ticker();
                    g.g_ticker();
                    g.gametic += 1;
                    if d.draw(g, Some(m)) {
                        d.v.wipe_finish();
                    }
                }
                if let Some(dir) = &dir {
                    let pal = d.v.palette(g.res.wad.lump("PLAYPAL"));
                    let mut o = b"P6 320 200 255\n".to_vec();
                    for &c in &d.v.screens[0] {
                        o.extend_from_slice(&pal[c as usize * 3..c as usize * 3 + 3]);
                    }
                    std::fs::write(format!("{}/{}_{:02}.ppm", dir, iwad, n), o).unwrap();
                    n += 1;
                }
            };
            tic(&mut g, &mut d, &mut m, &mut k, 3);
            assert!(g.gamestate == GameState::DemoScreen);
            let mut press = |g: &mut Game, d: &mut Display, m: &mut Menu, k: &mut Keys, s: &[i32]| {
                for &c in s {
                    k.event(g, d, m, c, true);
                    k.event(g, d, m, c, false);
                }
                tic(g, d, m, k, 3);
            };
            press(&mut g, &mut d, &mut m, &mut k, &[KEY_ENTER]);
            assert!(g.menuactive);
            press(&mut g, &mut d, &mut m, &mut k, &['o' as i32, KEY_ENTER]);
            press(&mut g, &mut d, &mut m, &mut k, &['s' as i32, 0xAE, 's' as i32, KEY_ENTER, 0xAC]);
            assert_eq!((m.blocks, g.snd.sfx_volume), (10, 56));
            press(&mut g, &mut d, &mut m, &mut k, &[KEY_BACK, KEY_BACK, 'n' as i32, KEY_ENTER]);
            if !g.commercial() {
                press(&mut g, &mut d, &mut m, &mut k, &[KEY_ENTER]);
            }
            press(&mut g, &mut d, &mut m, &mut k, &[KEY_ENTER]);
            assert!(g.gamestate == GameState::Level && g.usergame && !g.menuactive && g.gameskill == 2);
            for s in ["iddqd", "idkfa", "idclip"] {
                let s: Vec<i32> = s.bytes().map(|b| b as i32).collect();
                press(&mut g, &mut d, &mut m, &mut k, &s);
            }
            assert!(g.players[0].cheats == CF_GODMODE | CF_NOCLIP && g.players[0].cards == [true; 6]);
            let x = g.mo[g.players[0].mo].clone();
            k.event(&mut g, &mut d, &mut m, 0xAD, true);
            press(&mut g, &mut d, &mut m, &mut k, &[]);
            press(&mut g, &mut d, &mut m, &mut k, &[]);
            k.event(&mut g, &mut d, &mut m, 0xAD, false);
            let y = &g.mo[g.players[0].mo];
            assert!((x.x, x.y) != (y.x, y.y));
            press(&mut g, &mut d, &mut m, &mut k, &[9, 'g' as i32, 'm' as i32]);
            assert!(g.automapactive);
            let iddt: Vec<i32> = "iddtiddt".bytes().map(|b| b as i32).collect();
            press(&mut g, &mut d, &mut m, &mut k, &iddt);
            press(&mut g, &mut d, &mut m, &mut k, &['0' as i32]);
            press(&mut g, &mut d, &mut m, &mut k, &[9]);
            assert!(!g.automapactive);
            press(&mut g, &mut d, &mut m, &mut k, &[KEY_F1]);
            press(&mut g, &mut d, &mut m, &mut k, &[KEY_ESC, K_PAUSE]);
            assert!(g.paused);
            press(&mut g, &mut d, &mut m, &mut k, &[KEY_F1 + 9]);
            press(&mut g, &mut d, &mut m, &mut k, &['y' as i32]);
            assert!(g.quit);
        }
    }
}
