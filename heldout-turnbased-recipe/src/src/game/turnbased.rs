//! The turn-based variant (VARIANT.md): running and waiting tics, actions, the anchor.

use super::data::Action;
use super::fixed::*;
use super::pspr::PS_WEAPON;
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActionKind {
    Step,
    Weapon,
}

#[derive(Clone, Copy, Debug)]
pub struct Under {
    pub kind: ActionKind,
    /// Number of tics of the action that have run so far.
    pub tics: i32,
    pub first: TicCmd,
    /// Some earlier tic ended with the weapon neither ready nor raising.
    pub left_ready: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TurnBased {
    pub anchor: Angle,
    pub action: Option<Under>,
    /// Count of running and waiting tics (for tests and the display).
    pub running_tics: u64,
    pub waiting_tics: u64,
    /// The last level tic waited.
    pub last_waited: bool,
    /// The last tic didn't run the level at all (paused, menu).
    pub last_halted: bool,
}

pub const STEP_TICS: i32 = 8;
pub const MIN_WEAPON_TICS: i32 = 8;
pub const MAX_WEAPON_TICS: i32 = 105;
const ANG315: Angle = ANG270.wrapping_add(ANG45);

impl Default for ActionKind {
    fn default() -> Self {
        ActionKind::Step
    }
}

impl Game {
    /// Whether the variant applies to this game.
    pub fn turnbased_active(&self) -> bool {
        !self.netgame && !self.classic
    }

    fn player0_alive(&self) -> bool {
        self.playeringame[0] && self.players[0].playerstate == PlayerState::Live && self.players[0].mo.is_some()
    }

    /// Which action a delivered command starts (§3.1).
    pub fn action_for(&self, cmd: &TicCmd) -> Option<ActionKind> {
        if cmd.buttons & BT_SPECIAL != 0 {
            return None;
        }
        if cmd.buttons & BT_ATTACK != 0 || cmd.buttons & BT_CHANGE != 0 {
            return Some(ActionKind::Weapon);
        }
        if cmd.forwardmove != 0 || cmd.sidemove != 0 {
            return Some(ActionKind::Step);
        }
        if cmd.buttons & (BT_USE | BT_WAIT) != 0 {
            return Some(ActionKind::Step);
        }
        if let Some(mo) = self.players[0].mo {
            let a = self.mobjs[mo].angle.wrapping_add((cmd.angleturn as i32 as u32) << 16).wrapping_sub(self.tb.anchor);
            if a > ANG45 && a < ANG315 {
                return Some(ActionKind::Step);
            }
        }
        None
    }

    /// Decides whether this level tic runs. Called once per tic in which the level would run.
    /// Returns true if the level runs; sets player 0's command for the tic.
    pub fn turnbased_begin_tic(&mut self) -> bool {
        if !self.turnbased_active() {
            return true;
        }
        if !self.player0_alive() {
            self.tb.action = None;
            self.tb.last_waited = false;
            self.tb.running_tics += 1;
            return true;
        }
        if let Some(mut a) = self.tb.action {
            // a later tic of an action: the repeated command
            let n = a.tics + 1;
            let mut c = a.first;
            c.angleturn = 0;
            if a.kind == ActionKind::Weapon && a.first.buttons & BT_ATTACK != 0 {
                let fire = if n <= MIN_WEAPON_TICS { true } else { !a.left_ready };
                if !fire {
                    c.buttons &= !BT_ATTACK;
                }
            }
            self.players[0].cmd = c;
            a.tics = n - 1;
            self.tb.action = Some(a);
            self.tb.last_waited = false;
            self.tb.running_tics += 1;
            return true;
        }
        let cmd = self.players[0].cmd;
        match self.action_for(&cmd) {
            Some(kind) => {
                self.tb.action = Some(Under { kind, tics: 0, first: cmd, left_ready: false });
                self.tb.last_waited = false;
                self.tb.running_tics += 1;
                true
            }
            None => {
                // waiting tic: only the free turn
                if let Some(mo) = self.players[0].mo {
                    self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add((cmd.angleturn as i32 as u32) << 16);
                }
                self.tb.last_waited = true;
                self.tb.waiting_tics += 1;
                false
            }
        }
    }

    /// Bookkeeping at the end of a running tic.
    pub fn turnbased_end_tic(&mut self) {
        if !self.turnbased_active() {
            return;
        }
        if let Some(mo) = self.players[0].mo {
            if self.playeringame[0] {
                self.tb.anchor = self.mobjs[mo].angle;
            }
        }
        if !self.player0_alive() {
            self.tb.action = None;
            return;
        }
        let mut a = match self.tb.action {
            Some(a) => a,
            None => return,
        };
        a.tics += 1;
        let st = self.players[0].psprites[PS_WEAPON].state;
        let act = if st > 0 { self.info.states[st as usize].action } else { Action::None };
        let ready = act == Action::WeaponReady;
        if !ready && act != Action::RaiseWeapon {
            a.left_ready = true;
        }
        let done = match a.kind {
            ActionKind::Step => a.tics >= STEP_TICS,
            ActionKind::Weapon => (a.tics >= MIN_WEAPON_TICS && ready) || a.tics >= MAX_WEAPON_TICS,
        };
        self.tb.action = if done { None } else { Some(a) };
    }

    /// Every level start, rebirth or loading.
    pub fn turnbased_level_start(&mut self) {
        self.tb.action = None;
        if let Some(mo) = self.players[0].mo {
            self.tb.anchor = self.mobjs[mo].angle;
        }
    }
}
