//! Who gets a report and making commands (chapter 01 §2). OWNER: UI-A agent.
use super::keys;
use super::Event;
use crate::game::*;

#[derive(Debug, Clone)]
pub struct InputState {
    pub gamekeydown: [bool; 256],
    pub mousebuttons: [bool; 16],
    pub joybuttons: [bool; 16],
    /// unused mouse movement, already scaled by the sensitivity
    pub mousex: i32,
    pub mousey: i32,
    /// joystick axis positions
    pub joyx: i32,
    pub joyy: i32,
    pub turnheld: i32,
    /// next (+1) or previous (-1) weapon asked for since the last command
    pub weapon_step: i32,
    pub dclickstate: bool,
    pub dclicktime: i32,
    pub dclicks: i32,
    pub dclickstate2: bool,
    pub dclicktime2: i32,
    pub dclicks2: i32,
    /// commands made so far
    pub maketic: i32,
}

impl Default for InputState {
    fn default() -> Self {
        InputState {
            gamekeydown: [false; 256],
            mousebuttons: [false; 16],
            joybuttons: [false; 16],
            mousex: 0,
            mousey: 0,
            joyx: 0,
            joyy: 0,
            turnheld: 0,
            weapon_step: 0,
            dclickstate: false,
            dclicktime: 0,
            dclicks: 0,
            dclickstate2: false,
            dclicktime2: 0,
            dclicks2: 0,
            maketic: 0,
        }
    }
}

impl InputState {
    fn key(&self, k: i32) -> bool {
        k > 0 && (k as usize) < 256 && self.gamekeydown[k as usize]
    }
    fn mb(&self, b: i32) -> bool {
        (0..16).contains(&b) && self.mousebuttons[b as usize]
    }
    fn jb(&self, b: i32) -> bool {
        (0..16).contains(&b) && self.joybuttons[b as usize]
    }
}

fn bits(buttons: i32) -> [bool; 16] {
    let mut a = [false; 16];
    for (i, v) in a.iter_mut().enumerate() {
        *v = buttons & (1 << i) != 0;
    }
    a
}

impl Game {
    /// All keys and buttons count as released, movement dropped (chapter 01 §4.2 step 5).
    pub fn ui_clear_input(&mut self) {
        let i = &mut self.ui.input;
        i.gamekeydown = [false; 256];
        i.mousebuttons = [false; 16];
        i.joybuttons = [false; 16];
        i.mousex = 0;
        i.mousey = 0;
        i.joyx = 0;
        i.joyy = 0;
    }

    /// F12: the next player in the game becomes the viewed one (chapter 01 §2.3).
    fn spy_next(&mut self) {
        loop {
            self.displayplayer = (self.displayplayer + 1) % 4;
            if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer {
                break;
            }
        }
    }
}

/// True if the program was started with `-playdemo`.
fn playdemo_option(g: &Game) -> bool {
    g.singledemo && !g.timingdemo
}

/// Hands a report to menu, F12, title loop, chat, cheats, automap, finale, controls (chapter 01 §2.2).
pub fn responder(g: &mut Game, ev: &Event) {
    if g.is_doom2() && g.wad.find("MAP01").is_none() {
        return;
    }
    match ev {
        Event::Mouse { .. } if g.ui.cfg.use_mouse == 0 => return,
        Event::Joystick { .. } if g.ui.cfg.use_joystick == 0 => return,
        _ => {}
    }
    // 1. menu
    if crate::ui::menu::menu_responder(g, ev) {
        return;
    }
    // 2. F12
    if g.gamestate == GameState::Level {
        if let Event::KeyDown { code, .. } = *ev {
            if code == g.ui.cfg.key_spy && (g.deathmatch == 0 || playdemo_option(g)) {
                g.spy_next();
                return;
            }
        }
    }
    // 3. title loop
    if (g.demo.playback || g.gamestate == GameState::DemoScreen) && g.gameaction == GameAction::Nothing && !playdemo_option(g)
    {
        let open = match *ev {
            Event::KeyDown { .. } => true,
            Event::Mouse { buttons, .. } | Event::Joystick { buttons, .. } => buttons != 0,
            _ => false,
        };
        if open {
            g.m_start_control_panel();
        }
        return;
    }
    // 4. chat, cheats, automap
    if g.gamestate == GameState::Level {
        if crate::ui::hud::hu_responder(g, ev) {
            return;
        }
        if let Event::KeyDown { code, .. } = *ev {
            g.cheat_key(keys::ascii(code));
        }
        if crate::ui::automap::am_responder(g, ev) {
            return;
        }
    }
    // 5. finale
    if g.gamestate == GameState::Finale && crate::ui::finale::f_responder(g, ev) {
        return;
    }
    // 6. controls
    let cfg = &g.ui.cfg;
    let inp = &mut g.ui.input;
    match *ev {
        Event::KeyDown { code, .. } => {
            if code == cfg.key_pause {
                g.sendpause = true;
                return;
            }
            if code == cfg.key_nextweapon && code > 0 {
                inp.weapon_step = 1;
            } else if code == cfg.key_prevweapon && code > 0 {
                inp.weapon_step = -1;
            }
            if (0..256).contains(&code) {
                inp.gamekeydown[code as usize] = true;
            }
        }
        Event::KeyUp { code } => {
            if (0..256).contains(&code) {
                inp.gamekeydown[code as usize] = false;
            }
        }
        Event::Mouse { buttons, dx, dy } => {
            let nb = bits(buttons);
            for (b, step) in [(cfg.mouseb_nextweapon, 1), (cfg.mouseb_prevweapon, -1)] {
                if (0..16).contains(&b) && nb[b as usize] && !inp.mousebuttons[b as usize] {
                    inp.weapon_step = step;
                }
            }
            inp.mousebuttons = nb;
            inp.mousex = dx * (cfg.mouse_sensitivity + 5) / 10;
            inp.mousey = dy * (cfg.mouse_sensitivity + 5) / 10;
        }
        Event::Joystick { buttons, x, y } => {
            let nb = bits(buttons);
            for (b, step) in [(cfg.joyb_nextweapon, 1), (cfg.joyb_prevweapon, -1)] {
                if (0..16).contains(&b) && nb[b as usize] && !inp.joybuttons[b as usize] {
                    inp.weapon_step = step;
                }
            }
            inp.joybuttons = nb;
            inp.joyx = x;
            inp.joyy = y;
        }
    }
}

/// Weapon order of chapter 01 §2.6.
const WEAPON_ORDER: [i32; 9] =
    [WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG];

fn weapon_selectable(g: &Game, w: i32) -> bool {
    let p = &g.players[g.consoleplayer];
    if !p.weaponowned[w as usize] {
        return false;
    }
    if w == WP_SUPERSHOTGUN && !g.is_doom2() {
        return false;
    }
    if (w == WP_PLASMA || w == WP_BFG) && g.edition == Edition::Shareware {
        return false;
    }
    if w == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && p.powers[PW_STRENGTH] == 0 {
        return false;
    }
    true
}

/// Number for the command after a next/previous weapon request (chapter 01 §2.6).
fn next_weapon(g: &Game, dir: i32) -> i32 {
    let p = &g.players[g.consoleplayer];
    let cur = if p.pendingweapon != WP_NOCHANGE { p.pendingweapon } else { p.readyweapon };
    let start = WEAPON_ORDER.iter().position(|&w| w == cur).unwrap_or(0) as i32;
    let n = WEAPON_ORDER.len() as i32;
    let mut i = start;
    loop {
        i = (i + dir + n) % n;
        if i == start || weapon_selectable(g, WEAPON_ORDER[i as usize]) {
            break;
        }
    }
    match WEAPON_ORDER[i as usize] {
        WP_CHAINSAW => 0,
        WP_SUPERSHOTGUN => 2,
        w => w,
    }
}

/// Makes the local player's command for the next tic (chapter 01 §2.5).
pub fn build_ticcmd(g: &mut Game) -> Ticcmd {
    let mut cmd = Ticcmd::default();
    let me = g.consoleplayer;
    let mk = g.ui.input.maketic;
    g.ui.input.maketic += 1;
    cmd.consistancy = g.consistancy[me][(mk.rem_euclid(128)) as usize];
    let ticdup = g.ticdup.max(1);
    let scale = g.turbo_scale;
    let forwardmove = [25 * scale / 100, 50 * scale / 100];
    let sidemove = [24 * scale / 100, 40 * scale / 100];
    const ANGLETURN: [i32; 3] = [640, 1280, 320];
    let level = g.gamestate == GameState::Level;
    let cfg = g.ui.cfg.clone();
    let chat = g.hu_dequeue_chat_char();
    let wstep = std::mem::take(&mut g.ui.input.weapon_step);
    let wnum = if wstep != 0 && level { Some(next_weapon(g, wstep)) } else { None };
    let inp = &mut g.ui.input;

    // 1.
    let strafe = inp.key(cfg.key_strafe) || inp.mb(cfg.mouseb_strafe) || inp.jb(cfg.joyb_strafe);
    let speed = (inp.key(cfg.key_speed) || inp.jb(cfg.joyb_speed) || inp.mb(cfg.mouseb_speed) || cfg.joyb_speed >= 20) as usize;
    let mut forward = 0i32;
    let mut side = 0i32;
    let mut angle = 0i32;
    // 2.
    let right = inp.key(cfg.key_right) || inp.mb(cfg.mouseb_turnright);
    let left = inp.key(cfg.key_left) || inp.mb(cfg.mouseb_turnleft);
    if right || left || inp.joyx != 0 {
        inp.turnheld += ticdup;
    } else {
        inp.turnheld = 0;
    }
    let tspeed = if inp.turnheld < 6 { 2 } else { speed };
    // 3.
    if strafe {
        if right {
            side += sidemove[speed];
        }
        if left {
            side -= sidemove[speed];
        }
        if inp.joyx > 0 {
            side += sidemove[speed];
        }
        if inp.joyx < 0 {
            side -= sidemove[speed];
        }
    } else {
        if right {
            angle -= ANGLETURN[tspeed];
        }
        if left {
            angle += ANGLETURN[tspeed];
        }
        if inp.joyx > 0 {
            angle -= ANGLETURN[tspeed];
        }
        if inp.joyx < 0 {
            angle += ANGLETURN[tspeed];
        }
    }
    // 4.
    if inp.key(cfg.key_up) {
        forward += forwardmove[speed];
    }
    if inp.key(cfg.key_down) {
        forward -= forwardmove[speed];
    }
    if inp.joyy < 0 {
        forward += forwardmove[speed];
    }
    if inp.joyy > 0 {
        forward -= forwardmove[speed];
    }
    // 5.
    if inp.key(cfg.key_straferight) || inp.mb(cfg.mouseb_straferight) || inp.jb(cfg.joyb_straferight) {
        side += sidemove[speed];
    }
    if inp.key(cfg.key_strafeleft) || inp.mb(cfg.mouseb_strafeleft) || inp.jb(cfg.joyb_strafeleft) {
        side -= sidemove[speed];
    }
    // 6.
    cmd.chatchar = chat;
    // 7.
    if inp.key(cfg.key_fire) || inp.mb(cfg.mouseb_fire) || inp.jb(cfg.joyb_fire) {
        cmd.buttons |= BT_ATTACK;
    }
    if inp.key(cfg.key_use) || inp.jb(cfg.joyb_use) || inp.mb(cfg.mouseb_use) {
        cmd.buttons |= BT_USE;
        inp.dclicks = 0;
    }
    // 8.
    let wnum = wnum.or_else(|| (0..8).find(|&i| inp.key(cfg.key_weapon[i])).map(|i| i as i32));
    if let Some(w) = wnum {
        cmd.buttons |= BT_CHANGE | ((w as u8) << BT_WEAPONSHIFT);
    }
    // 9.
    if inp.mb(cfg.mouseb_forward) {
        forward += forwardmove[speed];
    }
    if inp.mb(cfg.mouseb_backward) {
        forward -= forwardmove[speed];
    }
    // 10.
    if cfg.dclick_use != 0 {
        let b = inp.mb(cfg.mouseb_forward);
        if b != inp.dclickstate && inp.dclicktime > 1 {
            inp.dclickstate = b;
            if b {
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
        let b2 = inp.mb(cfg.mouseb_strafe) || inp.jb(cfg.joyb_strafe);
        if b2 != inp.dclickstate2 && inp.dclicktime2 > 1 {
            inp.dclickstate2 = b2;
            if b2 {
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
    // 11.
    forward += inp.mousey;
    if strafe {
        side += inp.mousex * 2;
    } else {
        angle -= inp.mousex * 8;
    }
    inp.mousex = 0;
    inp.mousey = 0;
    // 12.
    let maxmove = forwardmove[1];
    forward = forward.clamp(-maxmove, maxmove);
    side = side.clamp(-maxmove, maxmove);
    cmd.forwardmove = forward as i8;
    cmd.sidemove = side as i8;
    cmd.angleturn = angle as i16;
    g.demo.quit_key_held = inp.key(cfg.key_demo_quit);
    // 13.
    if g.sendpause {
        g.sendpause = false;
        cmd.buttons = BT_SPECIAL | BTS_PAUSE;
    }
    if g.sendsave {
        g.sendsave = false;
        cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((g.savegameslot as u8) << BTS_SAVESHIFT);
    }
    // 14.
    if g.demo.recording || g.opts.has("-shorttics") {
        let desired = cmd.angleturn.wrapping_add(g.demo.turn_carry as i16);
        let rounded = (desired as u16).wrapping_add(128) & 0xff00;
        let rounded = rounded as i16;
        g.demo.turn_carry = desired.wrapping_sub(rounded) as i32;
        cmd.angleturn = rounded;
    }
    cmd
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::ui::menu::{menu_ticker, MenuId};

    pub fn game(wad: &str, extra: &[&str]) -> Game {
        let path = format!("{}/spec/iwads/{}", std::env::var("HOME").unwrap(), wad);
        let mut args: Vec<String> = vec!["-iwad".into(), path.clone()];
        args.extend(extra.iter().map(|s| s.to_string()));
        let mut g = Game::new(Options { args }, &path).unwrap();
        g.d_startup();
        g
    }
    pub fn step(g: &mut Game) {
        menu_ticker(g);
        let c = build_ticcmd(g);
        let me = g.consoleplayer;
        g.netcmds[me] = c;
        g.g_ticker();
    }
    pub fn down(g: &mut Game, code: i32) {
        responder(g, &Event::KeyDown { code, ch: keys::ascii(code) });
    }
    pub fn up(g: &mut Game, code: i32) {
        responder(g, &Event::KeyUp { code });
    }
    pub fn tap(g: &mut Game, code: i32) {
        down(g, code);
        up(g, code);
    }
    pub fn type_str(g: &mut Game, s: &str) {
        for c in s.bytes() {
            tap(g, keys::from_ascii(c).unwrap());
        }
    }

    #[test]
    fn movement_commands() {
        let mut g = game("freedoom2.wad", &["-warp", "1"]);
        step(&mut g);
        down(&mut g, keys::UP);
        let c = build_ticcmd(&mut g);
        assert_eq!(c.forwardmove, 25);
        down(&mut g, keys::SHIFT);
        assert_eq!(build_ticcmd(&mut g).forwardmove, 50);
        down(&mut g, keys::LEFT);
        let turns: Vec<i16> = (0..8).map(|_| build_ticcmd(&mut g).angleturn).collect();
        assert_eq!(turns, vec![320, 320, 320, 320, 320, 1280, 1280, 1280]);
        down(&mut g, keys::ALT);
        let c = build_ticcmd(&mut g);
        assert_eq!((c.sidemove, c.angleturn), (-40, 0));
        // sideways can reach 50
        down(&mut g, keys::from_ascii(b',').unwrap());
        assert_eq!(build_ticcmd(&mut g).sidemove, -50);
        g.ui_clear_input();
        down(&mut g, keys::CTRL);
        down(&mut g, keys::from_ascii(b'3').unwrap());
        let c = build_ticcmd(&mut g);
        assert_eq!(c.buttons, BT_ATTACK | BT_CHANGE | (2 << BT_WEAPONSHIFT));
        // pause key: exactly 129, not held
        tap(&mut g, keys::PAUSE);
        assert_eq!(build_ticcmd(&mut g).buttons, 129);
        // mouse
        responder(&mut g, &Event::Mouse { buttons: 0, dx: 10, dy: 4 });
        let c = build_ticcmd(&mut g);
        assert_eq!((c.angleturn, c.forwardmove), (-80, 4));
        assert_eq!(build_ticcmd(&mut g).angleturn, 0);
    }

    #[test]
    fn turbo_and_rounding() {
        let mut g = game("freedoom2.wad", &["-warp", "1", "-turbo", "256"]);
        down(&mut g, keys::UP);
        down(&mut g, keys::SHIFT);
        assert_eq!(build_ticcmd(&mut g).forwardmove, -128);
        g.ui_clear_input();
        g.demo.recording = true;
        g.demo.turn_carry = 0;
        down(&mut g, keys::LEFT);
        let a: Vec<i16> = (0..3).map(|_| build_ticcmd(&mut g).angleturn).collect();
        // 320 -> 256 (rest 64), 384 -> 512 (rest -128), 192 -> 256
        assert_eq!(a, vec![256, 512, 256]);
        g.demo.recording = false;
    }

    #[test]
    fn next_weapon() {
        let mut g = game("freedoom2.wad", &["-warp", "1"]);
        step(&mut g);
        g.ui.cfg.key_nextweapon = keys::from_ascii(b'e').unwrap();
        g.ui.cfg.key_prevweapon = keys::from_ascii(b'q').unwrap();
        g.players[0].weaponowned[WP_SHOTGUN as usize] = true;
        g.players[0].weaponowned[WP_SUPERSHOTGUN as usize] = true;
        tap(&mut g, keys::from_ascii(b'e').unwrap());
        let c = build_ticcmd(&mut g);
        assert_eq!(c.buttons, BT_CHANGE | (2 << BT_WEAPONSHIFT));
        assert_eq!(build_ticcmd(&mut g).buttons, 0);
        tap(&mut g, keys::from_ascii(b'q').unwrap());
        // pistol -> fist
        assert_eq!(build_ticcmd(&mut g).buttons, BT_CHANGE);
    }

    #[test]
    fn menu_new_game() {
        let mut g = game("freedoom2.wad", &[]);
        step(&mut g);
        assert_eq!(g.gamestate, GameState::DemoScreen);
        tap(&mut g, keys::from_ascii(b'x').unwrap());
        assert!(g.ui_menu_active());
        assert_eq!(g.ui.menu.current, MenuId::Main);
        tap(&mut g, keys::DOWN);
        assert_eq!(g.ui.menu.item_on, 1);
        tap(&mut g, keys::UP);
        tap(&mut g, keys::ENTER);
        assert_eq!(g.ui.menu.current, MenuId::Skill);
        assert_eq!(g.ui.menu.item_on, 2);
        tap(&mut g, keys::BACKSPACE);
        assert_eq!(g.ui.menu.current, MenuId::Main);
        tap(&mut g, keys::from_ascii(b'n').unwrap());
        tap(&mut g, keys::ENTER);
        tap(&mut g, keys::DOWN);
        tap(&mut g, keys::ENTER);
        assert!(!g.ui_menu_active());
        assert_eq!(g.gameaction, GameAction::NewGame);
        step(&mut g);
        assert_eq!((g.gamestate, g.gameskill, g.gamemap), (GameState::Level, 3, 1));
        // nightmare asks
        tap(&mut g, keys::ESCAPE);
        tap(&mut g, keys::ENTER);
        tap(&mut g, keys::from_ascii(b'n').unwrap());
        tap(&mut g, keys::ENTER);
        assert!(g.ui.menu.message.is_some());
        tap(&mut g, keys::from_ascii(b'x').unwrap()); // passed on
        assert!(g.ui.menu.message.is_some());
        tap(&mut g, keys::from_ascii(b'y').unwrap());
        assert!(!g.ui_menu_active());
        step(&mut g);
        assert_eq!(g.gameskill, 4);
    }

    fn snapshot(g: &Game) -> (i32, i32, i32, i32, i32) {
        let p = &g.players[0];
        let m = &g.lvl.mobjs[p.mo.unwrap()];
        (m.x, m.y, m.angle as i32, p.health, g.leveltime)
    }

    #[test]
    fn save_load_round_trip() {
        let dir = std::env::temp_dir().join(format!("hf_save_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let d = dir.to_string_lossy().to_string();
        let mut g = game("freedoom2.wad", &["-warp", "1", "-savedir", &d]);
        down(&mut g, keys::UP);
        down(&mut g, keys::LEFT);
        for _ in 0..40 {
            step(&mut g);
        }
        g.ui_clear_input();
        tap(&mut g, keys::F1 + 1);
        assert_eq!(g.ui.menu.current, MenuId::Save);
        tap(&mut g, keys::ENTER);
        assert!(g.ui.menu.save_string_enter);
        assert_eq!(g.ui.menu.savegamestrings[0], "");
        type_str(&mut g, "ab1");
        tap(&mut g, keys::ENTER);
        assert!(!g.ui_menu_active());
        let c = build_ticcmd(&mut g);
        assert_eq!(c.buttons, BT_SPECIAL | BTS_SAVEGAME);
        g.sendsave = true;
        step(&mut g); // carries the save button
        let snap = snapshot(&g);
        step(&mut g); // writes the file at the start of the tic
        let data = std::fs::read(dir.join("doomsav0.dsg")).unwrap();
        assert_eq!(&data[..4], b"AB1\0");
        for _ in 0..3 {
            step(&mut g);
        }
        assert_eq!(g.players[0].message, None);
        assert_eq!(g.ui.hud.message_text, "game saved.");
        down(&mut g, keys::DOWN);
        for _ in 0..30 {
            step(&mut g);
        }
        g.ui_clear_input();
        assert_ne!(snapshot(&g), snap);
        tap(&mut g, keys::F1 + 2);
        assert_eq!(g.ui.menu.current, MenuId::Load);
        assert!(g.ui.menu.load_ok[0] && !g.ui.menu.load_ok[1]);
        tap(&mut g, keys::ENTER);
        assert_eq!(g.gameaction, GameAction::LoadGame);
        g.gameaction = GameAction::Nothing;
        g.g_do_load_game();
        assert_eq!(snapshot(&g), snap);
        step(&mut g);
        // quick save asks for a slot first, then remembers it
        tap(&mut g, keys::F1 + 5);
        assert_eq!(g.ui.menu.current, MenuId::Save);
        tap(&mut g, keys::DOWN);
        tap(&mut g, keys::ENTER);
        type_str(&mut g, "q");
        tap(&mut g, keys::ENTER);
        assert_eq!(g.ui.menu.quick_save_slot, 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cheats() {
        let mut g = game("freedoom2.wad", &["-warp", "1"]);
        step(&mut g);
        type_str(&mut g, "iddqd");
        assert!(g.players[0].cheats & CF_GODMODE != 0);
        assert_eq!(g.players[0].message, Some(g.text("cheat god mode on")));
        type_str(&mut g, "iiddqd");
        assert!(g.players[0].cheats & CF_GODMODE != 0);
        type_str(&mut g, "idkfa");
        assert!(g.players[0].weaponowned.iter().all(|&w| w) && g.players[0].cards.iter().all(|&c| c));
        assert_eq!(g.players[0].ammo, g.players[0].maxammo);
        type_str(&mut g, "idbeholdv");
        assert!(g.players[0].powers[PW_INVULNERABILITY] > 0);
        type_str(&mut g, "idclev07");
        assert_eq!(g.gameaction, GameAction::NewGame);
        step(&mut g);
        assert_eq!(g.gamemap, 7);
        type_str(&mut g, "idclev99");
        assert_eq!(g.gameaction, GameAction::Nothing);
        type_str(&mut g, "idmypos");
        assert!(g.players[0].message.as_deref().unwrap().starts_with("ang=0x"));
    }

    #[test]
    fn messages_and_switch() {
        let mut g = game("freedoom2.wad", &["-warp", "1"]);
        step(&mut g);
        g.players[0].message = Some("hello".into());
        step(&mut g);
        assert!(g.ui.hud.message_on);
        for _ in 0..139 {
            step(&mut g);
        }
        assert!(g.ui.hud.message_on);
        step(&mut g);
        assert!(!g.ui.hud.message_on);
        // F8 switches off with priority
        tap(&mut g, keys::F1 + 7);
        assert!(!g.ui.cfg.show_messages);
        step(&mut g);
        assert_eq!(g.ui.hud.message_text, g.text("messages off"));
        g.players[0].message = Some("waits".into());
        step(&mut g);
        assert_eq!(g.ui.hud.message_text, g.text("messages off"));
        // Enter shows the last message again, and is used up
        tap(&mut g, keys::ENTER);
        assert!(g.ui.hud.message_on && g.ui.hud.message_counter == 140);
        // F11 gamma
        tap(&mut g, keys::F11);
        assert_eq!(g.ui.cfg.usegamma, 1);
        // view size
        tap(&mut g, keys::MINUS);
        assert_eq!(g.ui.cfg.screenblocks, 8);
    }

    #[test]
    fn menu_drawing_png() {
        use crate::render::video::*;
        let mut g = game("freedoom2.wad", &["-warp", "1"]);
        step(&mut g);
        let font = Font::load(&g.wad);
        let out = std::env::var("MENU_PNG").ok();
        let mut shots: Vec<(String, Screen)> = Vec::new();
        let mut shot = |g: &mut Game, name: &str| {
            let mut scr = Screen::default();
            crate::render::menu_draw::draw_messages(g, &mut scr, &font);
            crate::render::menu_draw::draw_menus(g, &mut scr, &font);
            shots.push((name.to_string(), scr));
        };
        g.players[0].message = Some("Picked up a stimpack.".into());
        step(&mut g);
        tap(&mut g, keys::ESCAPE);
        shot(&mut g, "main");
        tap(&mut g, keys::from_ascii(b'o').unwrap());
        tap(&mut g, keys::ENTER);
        shot(&mut g, "options");
        tap(&mut g, keys::from_ascii(b's').unwrap());
        tap(&mut g, keys::from_ascii(b's').unwrap());
        tap(&mut g, keys::ENTER);
        shot(&mut g, "sound");
        tap(&mut g, keys::ESCAPE);
        tap(&mut g, keys::F1 + 1);
        tap(&mut g, keys::ENTER);
        type_str(&mut g, "hello");
        shot(&mut g, "save");
        tap(&mut g, keys::ESCAPE);
        tap(&mut g, keys::ESCAPE);
        tap(&mut g, keys::F1 + 9);
        shot(&mut g, "quit");
        tap(&mut g, keys::from_ascii(b'n').unwrap());
        tap(&mut g, keys::F1);
        shot(&mut g, "help");
        if let Some(dir) = out {
            let pal = palette_rgb(&g.wad, 0, 0);
            for (n, s) in &shots {
                write_png(&format!("{}/{}.png", dir, n), 320, 200, &to_rgb(s, &pal)).unwrap();
            }
        }
    }
}

#[cfg(test)]
mod tests_doom1 {
    use super::tests::*;
    use super::*;
    use crate::ui::menu::MenuId;

    #[test]
    fn doom1_menus_and_music() {
        let mut g = game("freedoom1.wad", &["-warp", "1", "1"]);
        step(&mut g);
        tap(&mut g, keys::ESCAPE);
        tap(&mut g, keys::ENTER);
        assert_eq!(g.ui.menu.current, MenuId::Episode);
        assert_eq!(g.menu_def(MenuId::Episode).items.len(), 4);
        tap(&mut g, keys::BACKSPACE);
        tap(&mut g, keys::from_ascii(b'r').unwrap());
        tap(&mut g, keys::ENTER);
        assert_eq!(g.ui.menu.current, MenuId::Read2);
        tap(&mut g, keys::BACKSPACE);
        assert_eq!(g.ui.menu.current, MenuId::Main);
        tap(&mut g, keys::ESCAPE);
        tap(&mut g, keys::F1);
        assert_eq!(g.ui.menu.current, MenuId::Read2);
        tap(&mut g, keys::BACKSPACE);
        assert_eq!(g.ui.menu.current, MenuId::Read2);
        tap(&mut g, keys::ENTER);
        assert_eq!(g.ui.menu.current, MenuId::Main);
        tap(&mut g, keys::ESCAPE);
        assert!(!g.ui_menu_active());
        type_str(&mut g, "idmus19");
        assert_eq!(g.players[0].message, Some(g.text("cheat music")));
        type_str(&mut g, "idmus49");
        assert_eq!(g.players[0].message, Some(g.text("cheat no such music")));
        type_str(&mut g, "idclev52");
        assert_eq!(g.gameaction, GameAction::Nothing);
        type_str(&mut g, "idclev23");
        step(&mut g);
        assert_eq!((g.gameepisode, g.gamemap), (2, 3));
    }
}
