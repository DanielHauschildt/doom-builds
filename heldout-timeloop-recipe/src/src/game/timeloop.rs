//! The time-loop variant (VARIANT.md).
use super::*;
use crate::tables::*;

impl EntryValues {
    pub fn from_player(p: &Player) -> Self {
        EntryValues {
            health: p.health,
            armorpoints: p.armorpoints,
            armortype: p.armortype,
            weaponowned: p.weaponowned,
            ammo: p.ammo,
            maxammo: p.maxammo,
            backpack: p.backpack,
            readyweapon: p.readyweapon,
            pendingweapon: p.pendingweapon,
            attackdown: p.attackdown,
            usedown: p.usedown,
        }
    }
    pub fn apply(&self, p: &mut Player) {
        p.health = self.health;
        p.armorpoints = self.armorpoints;
        p.armortype = self.armortype;
        p.weaponowned = self.weaponowned;
        p.ammo = self.ammo;
        p.maxammo = self.maxammo;
        p.backpack = self.backpack;
        p.readyweapon = self.readyweapon;
        p.pendingweapon = self.pendingweapon;
        p.attackdown = self.attackdown;
        p.usedown = self.usedown;
    }
    /// 25 values in the order of variant §8.
    pub fn to_values(&self) -> Vec<i32> {
        let mut v = vec![self.health, self.armorpoints, self.armortype];
        v.extend(self.weaponowned.iter().map(|&b| b as i32));
        v.extend(self.ammo);
        v.extend(self.maxammo);
        v.push(self.backpack as i32);
        v.push(self.readyweapon);
        v.push(self.pendingweapon);
        v.push(self.attackdown as i32);
        v.push(self.usedown as i32);
        v
    }
    pub fn from_values(v: &[i32]) -> Self {
        let mut e = EntryValues { health: v[0], armorpoints: v[1], armortype: v[2], ..Default::default() };
        for i in 0..9 {
            e.weaponowned[i] = v[3 + i] != 0;
        }
        for i in 0..4 {
            e.ammo[i] = v[12 + i];
            e.maxammo[i] = v[16 + i];
        }
        e.backpack = v[20] != 0;
        e.readyweapon = v[21];
        e.pendingweapon = v[22];
        e.attackdown = v[23] != 0;
        e.usedown = v[24] != 0;
        e
    }
}

pub fn cmd_to_bytes(c: &TicCmd) -> [u8; 4] {
    [c.forwardmove as u8, c.sidemove as u8, (c.angleturn as u16 >> 8) as u8, c.buttons]
}

impl Game {
    /// Loop length L (variant §2.4).
    pub fn loop_length(&self) -> i32 {
        let par = if self.mode == Mode::Commercial {
            if (1..=32).contains(&self.gamemap) { Some(flow::CPARS[(self.gamemap - 1) as usize]) } else { None }
        } else if (1..=3).contains(&self.gameepisode) && (1..=9).contains(&self.gamemap) {
            Some(flow::PARS[self.gameepisode as usize][self.gamemap as usize])
        } else if self.gameepisode == 4 && (1..=9).contains(&self.gamemap) {
            Some(flow::CPARS[self.gamemap as usize])
        } else {
            None
        };
        match par {
            Some(p) if (1..=1000).contains(&p) => (35 * (p / 2).max(60)).min(35 * 210),
            _ => 2100,
        }
    }

    /// Before step 1 of chapter 03 §3 (variant §2.2 step 1).
    pub fn timeloop_before_level_start(&mut self) {
        self.timeloop.active = !self.netgame && !self.timeloop_disabled;
        if !self.timeloop.active || self.tl_new_loop {
            return;
        }
        let tl = &mut self.timeloop;
        tl.start_position = self.rng.prndindex as i32;
        tl.loop_number = 1;
        tl.total_time = 0;
        tl.stored = [None, None, None];
        tl.current.clear();
        if !self.tl_loading {
            for i in 1..4 {
                self.playeringame[i] = false;
            }
        }
    }

    /// After all things are placed (variant §3.1).
    pub fn timeloop_spawn_ghost_bodies(&mut self) {
        if !self.timeloop.active || self.tl_loading {
            return;
        }
        let start = self.playerstarts[0];
        for g in 1..4 {
            if self.playeringame[g] && self.timeloop.stored[g - 1].is_some() {
                self.spawn_player_body(g, start, false);
            }
        }
    }

    /// After the level start (variant §2.2 step 2).
    pub fn timeloop_after_level_start(&mut self) {
        if !self.timeloop.active {
            self.tl_new_loop = false;
            return;
        }
        if !self.tl_new_loop {
            self.timeloop.entry = EntryValues::from_player(&self.players[0]);
            self.timeloop.length = self.loop_length();
        }
        self.tl_new_loop = false;
    }

    /// Variant §2.4.
    pub fn do_new_loop(&mut self, kept: bool) {
        self.gameaction = GameAction::Nothing;
        let tl = &mut self.timeloop;
        if kept {
            let slot = ((tl.loop_number - 1) % 3) as usize;
            tl.stored[slot] = Some(std::mem::take(&mut tl.current));
        }
        tl.total_time += self.leveltime;
        tl.loop_number += 1;
        tl.current.clear();
        self.rng.prndindex = tl.start_position as usize;
        for p in 0..4 {
            if p == 0 || self.timeloop.stored[p - 1].is_some() {
                let cheats = self.players[p].cheats;
                self.player_reborn(p);
                let e = self.timeloop.entry.clone();
                e.apply(&mut self.players[p]);
                if p == 0 {
                    self.players[p].cheats = cheats;
                }
                self.players[p].playerstate = PlayerState::Live;
                self.playeringame[p] = true;
            } else {
                self.playeringame[p] = false;
            }
        }
        self.tl_new_loop = true;
        self.do_load_level();
    }

    /// Before step 1 of chapter 01 §6.2 (variant §4). Returns the time for player 0.
    pub fn timeloop_on_completed(&mut self) -> Option<i32> {
        if !self.timeloop.active {
            return None;
        }
        for i in 1..4 {
            self.playeringame[i] = false;
        }
        Some(self.timeloop.total_time + self.leveltime)
    }

    /// At the start of a player's turn (variant §3.2).
    pub fn timeloop_player_cmd(&mut self, p: usize) {
        if !self.timeloop.active {
            return;
        }
        if p == 0 {
            let b = cmd_to_bytes(&self.players[0].cmd);
            self.timeloop.current.push(b);
        } else if let Some(list) = &self.timeloop.stored[p - 1] {
            let e = list.get(self.leveltime as usize).copied().unwrap_or([0; 4]);
            let c = &mut self.players[p].cmd;
            c.forwardmove = e[0] as i8;
            c.sidemove = e[1] as i8;
            c.angleturn = ((e[2] as u16) << 8) as i16;
            c.buttons = e[3];
        }
    }

    /// After the level clock went up (variant §2.3, §5).
    pub fn timeloop_after_level_tic(&mut self) {
        if !self.timeloop.active {
            return;
        }
        let l = self.timeloop.length;
        let t = self.leveltime;
        if t >= l - 175 && t <= l - 35 && (l - t) % 35 == 0 {
            self.start_sound(sound::Origin::None, SFX_SWTCHN);
        }
        if t == l && self.gameaction == GameAction::Nothing {
            self.gameaction = GameAction::NewLoop(true);
        }
    }

    /// The text of variant §5 and whether it is shown in this picture.
    pub fn timeloop_hud_text(&self) -> Option<String> {
        if !self.timeloop.active || self.gamestate != GameState::Level {
            return None;
        }
        let l = self.timeloop.length;
        let t = self.leveltime;
        if t >= l - 350 && (t / 8) % 2 != 0 {
            return None;
        }
        let secs = ((l - t + 34) / 35).max(0);
        Some(format!("LOOP {}  {}:{:02}", self.timeloop.loop_number, secs / 60, secs % 60))
    }
}
