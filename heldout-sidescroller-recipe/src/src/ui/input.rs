//! Making a command from the held controls (chapter 01 §2.5 with VARIANT §6).
use super::settings::Settings;
use super::Event;
use crate::game::*;

#[derive(Default)]
pub struct InputState {
    pub keys: Vec<bool>,
    pub mouse_buttons: i32,
    pub mouse_dx: i32,
    pub mouse_dy: i32,
    pub pause_request: bool,
    pub save_request: Option<i32>,
    pub next_weapon: i32,
}

impl InputState {
    pub fn held(&self, k: i32) -> bool { k >= 0 && (k as usize) < self.keys.len() && self.keys[k as usize] }
    fn mb(&self, b: i32) -> bool { b >= 0 && b < 8 && self.mouse_buttons & (1 << b) != 0 }

    /// Step 6 of chapter 01 §2.2.
    pub fn event(&mut self, ev: Event, set: &Settings) {
        if self.keys.is_empty() { self.keys = vec![false; 512]; }
        match ev {
            Event::KeyDown(k) => {
                if k == set.key_pause { self.pause_request = true; return; }
                if k == set.key_prevweapon && k >= 0 { self.next_weapon = -1; }
                if k == set.key_nextweapon && k >= 0 { self.next_weapon = 1; }
                if (0..512).contains(&k) { self.keys[k as usize] = true; }
            }
            Event::KeyUp(k) => { if (0..512).contains(&k) { self.keys[k as usize] = false; } }
            Event::Mouse { buttons, dx, dy } => {
                let newly = buttons & !self.mouse_buttons;
                if set.mouseb_prevweapon >= 0 && newly & (1 << set.mouseb_prevweapon) != 0 { self.next_weapon = -1; }
                if set.mouseb_nextweapon >= 0 && newly & (1 << set.mouseb_nextweapon) != 0 { self.next_weapon = 1; }
                self.mouse_buttons = buttons;
                self.mouse_dx = dx * (set.mouse_sensitivity + 5) / 10;
                self.mouse_dy = dy * (set.mouse_sensitivity + 5) / 10;
            }
        }
    }

    /// Forgets all held controls (a level start clears the input, chapter 01 §4.2).
    pub fn clear(&mut self) {
        for k in self.keys.iter_mut() { *k = false; }
        self.mouse_buttons = 0; self.mouse_dx = 0; self.mouse_dy = 0;
        self.next_weapon = 0;
    }

    /// Makes the command for the local player.
    pub fn build_cmd(&mut self, g: &Game, set: &Settings) -> TicCmd {
        if self.keys.is_empty() { self.keys = vec![false; 512]; }
        let mut cmd = TicCmd::default();
        cmd.chatchar = 0;
        let run = self.held(set.key_speed) || self.mb(set.mouseb_speed) || set.joyb_speed >= 20;
        let speed = (if run { 50 } else { 25 }) * g.turbo_scale / 100;
        let mut side = 0i32;
        if self.held(set.key_right) || self.held(set.key_straferight) { side += speed; }
        if self.held(set.key_left) || self.held(set.key_strafeleft) { side -= speed; }
        let jump = self.held(set.key_up) || self.mb(set.mouseb_strafe) || self.mb(set.mouseb_forward);
        if jump { cmd.buttons |= 64; }
        if self.held(set.key_fire) || self.mb(set.mouseb_fire) { cmd.buttons |= BT_ATTACK; }
        if self.held(set.key_use) || self.mb(set.mouseb_use) { cmd.buttons |= BT_USE; }
        // weapon
        if self.next_weapon != 0 && g.gamestate == GameState::Level {
            let w = next_weapon(g, self.next_weapon);
            cmd.buttons |= BT_CHANGE | ((w as u8) << 3);
        } else {
            for i in 0..8 {
                if self.held(set.key_weapon[i]) { cmd.buttons |= BT_CHANGE | ((i as u8) << 3); break; }
            }
        }
        self.next_weapon = 0;
        // mouse movement does nothing on the route
        self.mouse_dx = 0; self.mouse_dy = 0;
        let maxm = 50 * g.turbo_scale / 100;
        side = side.clamp(-maxm, maxm);
        cmd.sidemove = side as i8;
        cmd.forwardmove = 0;
        cmd.angleturn = 0;
        if self.pause_request {
            self.pause_request = false;
            cmd.buttons = BT_SPECIAL | 1;
        }
        if let Some(slot) = self.save_request.take() {
            cmd.buttons = BT_SPECIAL | 2 | ((slot as u8) << 2);
        }
        cmd
    }
}

/// Chapter 01 §2.6.
fn next_weapon(g: &Game, dir: i32) -> i32 {
    let p = &g.players[g.consoleplayer];
    // order: fist, chainsaw, pistol, shotgun, SSG, chaingun, rocket, plasma, BFG
    const ORDER: [usize; 9] = [0, 7, 1, 2, 8, 3, 4, 5, 6];
    let cur = (if p.pendingweapon != WP_NOCHANGE { p.pendingweapon } else { p.readyweapon }) as usize;
    let start = ORDER.iter().position(|&w| w == cur).unwrap_or(0) as i32;
    let ok = |w: usize| -> bool {
        if !p.weaponowned[w] { return false; }
        if w == 8 && g.mode != Mode::Commercial { return false; }
        if (w == 5 || w == 6) && g.mode == Mode::Shareware { return false; }
        if w == 0 && p.weaponowned[7] && p.powers[PW_STRENGTH] == 0 { return false; }
        true
    };
    let mut i = start;
    loop {
        i = (i + dir).rem_euclid(9);
        if i == start || ok(ORDER[i as usize]) { break; }
    }
    match ORDER[i as usize] { 7 => 0, 8 => 2, w => w as i32 }
}
