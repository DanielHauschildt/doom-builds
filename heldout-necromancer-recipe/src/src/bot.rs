//! Test pilot: steers the local player from a script so that recordings reach given situations.
//! Only active with the hidden environment variable NECRO_BOT=<script>. Used with -record to make test recordings.
//!
//! Script lines (one per step, '#' comments):
//!   wait N                 — do nothing for N tics
//!   fire N TYPE [thrall|normal|any]  — face the nearest living object of TYPE (mobj type number) and fire,
//!                          until that object dies or N tics have passed
//!   aim N TYPE [..]        — the same without firing
//!   face DEG N             — turn to the absolute angle DEG (0 = east, 90 = north) during N tics
//!   walk X Y N             — walk toward map point (X, Y) for at most N tics (stops within 24 units)
//!   weapon K               — select weapon slot K (0..7)
//!   shoot N                — hold fire for N tics without turning
//!   walkcorpse N           — walk onto the nearest corpse and stay there for the rest of N tics
//!   save SLOT              — press the save button for SLOT
//!   use                    — press use once
//!   end                    — stop recording (the program ends)
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::info::*;

#[derive(Clone, Debug)]
enum Step {
    Wait(i32),
    Fire(i32, usize, i32, bool),
    Shoot(i32),
    Face(Angle, i32),
    Walk(Fixed, Fixed, i32),
    WalkCorpse(i32),
    Weapon(i32),
    Use,
    Save(i32),
    End,
}

pub struct Bot { steps: Vec<Step>, pc: usize, left: i32, lock: Option<usize> }

impl Bot {
    pub fn from_env() -> Option<Bot> {
        let path = std::env::var("NECRO_BOT").ok()?;
        let text = std::fs::read_to_string(&path).ok()?;
        let mut steps = Vec::new();
        for line in text.lines() {
            let line = line.split('#').next().unwrap().trim();
            if line.is_empty() { continue; }
            let w: Vec<&str> = line.split_whitespace().collect();
            let n = |i: usize| -> i32 { w.get(i).and_then(|s| s.parse().ok()).unwrap_or(0) };
            let filt = |i: usize| -> i32 { match w.get(i).copied() { Some("thrall") => 1, Some("normal") => 2, _ => 0 } };
            steps.push(match w[0] {
                "wait" => Step::Wait(n(1)),
                "fire" => Step::Fire(n(1), n(2) as usize, filt(3), true),
                "aim" => Step::Fire(n(1), n(2) as usize, filt(3), false),
                "shoot" => Step::Shoot(n(1)),
                "face" => Step::Face(((n(1) as i64 * (1i64 << 32) / 360) as u32), n(2)),
                "walk" => Step::Walk(n(1) << FRACBITS, n(2) << FRACBITS, n(3)),
                "weapon" => Step::Weapon(n(1)),
                "walkcorpse" => Step::WalkCorpse(n(1)),
                "save" => Step::Save(n(1)),
                "use" => Step::Use,
                "end" => Step::End,
                o => panic!("bot: unknown step {}", o),
            });
        }
        Some(Bot { steps, pc: 0, left: -1, lock: None })
    }
}

fn continue_wait() {}

fn turn_toward(cur: Angle, want: Angle) -> i16 {
    let delta = want.wrapping_sub(cur) as i32;
    // Recorded turns keep only the upper byte: round to a multiple of 256.
    let t = (delta >> 16).clamp(-32768 + 128, 32767 - 128);
    (((t + 128) >> 8) << 8) as i16
}

impl Game {
    pub fn bot_command(&mut self, bot: &mut Bot) {
        let cp = self.consoleplayer;
        let mut cmd = TicCmd::default();
        let Some(mo) = self.players[cp].mo else { self.netcmds[cp] = cmd; return; };
        if self.gamestate != GameState::Level { self.netcmds[cp] = cmd; return; }
        let (px, py, pa) = (self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[mo].angle);
        if std::env::var_os("NECRO_BOTDBG").is_some() { eprintln!("bot lt {} pos {} {} ang {} pc {} left {} wpn {} pend {} ammo {:?} psp {:?}", self.leveltime, px >> 16, py >> 16, (pa as u64 * 360) >> 32, bot.pc, bot.left, self.players[cp].readyweapon, self.players[cp].pendingweapon, self.players[cp].ammo, self.players[cp].psprites[0].state); }
        loop {
            let Some(step) = self.bot_step(bot) else { break; };
            match step {
                Step::Wait(_) => {}
                Step::Shoot(_) => { cmd.buttons |= BT_ATTACK; }
                Step::Fire(_, ty, filt, fire) => {
                    if let Some(l) = bot.lock {
                        if self.mobjs[l].health <= 0 || self.mobjs[l].removed { bot.left = 0; bot.lock = None; continue; }
                        let want = point_to_angle2(px, py, self.mobjs[l].x, self.mobjs[l].y);
                        cmd.angleturn = turn_toward(pa, want);
                        if fire && self.bot_may_press(cp) { cmd.buttons |= BT_ATTACK; }
                        break;
                    }
                    let mut best: Option<(usize, Fixed)> = None;
                    for m in self.mobjs_in_order() {
                        let o = &self.mobjs[m];
                        if o.type_ != ty || o.health <= 0 || o.flags & MF_SHOOTABLE == 0 { continue; }
                        let th = o.flags & MF_THRALL != 0;
                        if (filt == 1 && !th) || (filt == 2 && th) { continue; }
                        let d = aprox_distance(o.x.wrapping_sub(px), o.y.wrapping_sub(py));
                        if best.map(|(_, bd)| d < bd).unwrap_or(true) { best = Some((m, d)); }
                    }
                    if let Some((m, _)) = best {
                        bot.lock = Some(m);
                        let want = point_to_angle2(px, py, self.mobjs[m].x, self.mobjs[m].y);
                        cmd.angleturn = turn_toward(pa, want);
                        if fire && self.bot_may_press(cp) { cmd.buttons |= BT_ATTACK; }
                    }
                }
                Step::Face(a, _) => { cmd.angleturn = turn_toward(pa, a); }
                Step::Walk(x, y, _) => {
                    let d = aprox_distance(x.wrapping_sub(px), y.wrapping_sub(py));
                    if d < 24 * FRACUNIT { bot.left = 0; continue; }
                    let want = point_to_angle2(px, py, x, y);
                    cmd.angleturn = turn_toward(pa, want);
                    let off = want.wrapping_sub(pa) as i32;
                    if off.unsigned_abs() < (ANG45 / 2) { cmd.forwardmove = if d > 200 * FRACUNIT { 50 } else if d > 80 * FRACUNIT { 20 } else { 8 }; }
                }
                Step::WalkCorpse(_) => {
                    let mut best: Option<(usize, Fixed)> = None;
                    for m in self.mobjs_in_order() {
                        let o = &self.mobjs[m];
                        if o.flags & MF_CORPSE == 0 || o.player.is_some() { continue; }
                        let d = aprox_distance(o.x.wrapping_sub(px), o.y.wrapping_sub(py));
                        if best.map(|(_, bd)| d < bd).unwrap_or(true) { best = Some((m, d)); }
                    }
                    let Some((m, d)) = best else { bot.left = 0; continue; };
                    if d < 6 * FRACUNIT { continue_wait(); break; }
                    let want = point_to_angle2(px, py, self.mobjs[m].x, self.mobjs[m].y);
                    cmd.angleturn = turn_toward(pa, want);
                    let off = want.wrapping_sub(pa) as i32;
                    if off.unsigned_abs() < (ANG45 / 2) { cmd.forwardmove = if d > 80 * FRACUNIT { 20 } else { 4 }; }
                }
                Step::Weapon(k) => { cmd.buttons |= BT_CHANGE | ((k as u8) << BT_WEAPONSHIFT); }
                Step::Use => { cmd.buttons |= BT_USE; }
                Step::Save(slot) => {
                    self.savedescription = format!("TEST {}", slot);
                    cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((slot as u8) << BTS_SAVESHIFT);
                }
                Step::End => { self.demo_quit_key = true; }
            }
            break;
        }
        self.netcmds[cp] = cmd;
    }

    /// Rocket launcher and BFG need the button released between shots.
    fn bot_may_press(&self, cp: usize) -> bool {
        let w = self.players[cp].readyweapon;
        !(w == WP_MISSILE || w == WP_BFG) || self.leveltime % 2 == 0
    }

    fn bot_step(&mut self, bot: &mut Bot) -> Option<Step> {
        loop {
            let step = bot.steps.get(bot.pc)?.clone();
            if bot.left < 0 {
                bot.left = match step { Step::Wait(n) | Step::Shoot(n) | Step::Fire(n, ..) | Step::Face(_, n) | Step::Walk(_, _, n) | Step::WalkCorpse(n) => n, _ => 1 };
            }
            if bot.left == 0 { bot.pc += 1; bot.left = -1; bot.lock = None; continue; }
            bot.left -= 1;
            return Some(step);
        }
    }
}
