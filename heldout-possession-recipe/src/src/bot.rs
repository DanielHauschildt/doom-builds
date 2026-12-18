//! A test player that drives the possession rules (used with -record to make test recordings).
//! Plan words (comma separated, from -bot): `hunt` (wound and possess a monster), `fight` (host attacks
//! other monsters), `walk` (host walks and turns), `use` (host presses use), `cancel@N` (press possess
//! again N tics after taking over), `wait` (let the time run out), `again` (after the end, hunt again),
//! `hurtbody` (keep body in view of monsters), `kinds=a/b/c` (preferred host types).
use crate::data::tables::*;
use crate::fixed::*;
use crate::game::*;

pub struct Bot {
    pub plan: Vec<String>,
    pub possessed_at: Option<i32>,
    pub ends: i32,
    pub toggle: bool,
    pub last_target: Option<Id>,
    pub stuck: i32,
    pub lastpos: (i32, i32),
    pub wander: i32,
}

impl Bot {
    pub fn new(plan: &str) -> Bot {
        Bot { plan: plan.split(',').map(String::from).collect(), possessed_at: None, ends: 0, toggle: false, last_target: None, stuck: 0, lastpos: (0, 0), wander: 0 }
    }
    fn has(&self, w: &str) -> bool { self.plan.iter().any(|p| p == w) }
    fn param(&self, w: &str) -> Option<i32> {
        self.plan.iter().find_map(|p| p.strip_prefix(&format!("{}@", w)).and_then(|v| v.parse().ok()))
    }

    fn turn_to(from: &Mobj, x: Fixed, y: Fixed) -> (i16, i64) {
        let want = point_to_angle2(from.x, from.y, x, y);
        let diff = want.wrapping_sub(from.angle) as i32 as i64;
        // angleturn << 16 is added; keep multiples of 256 (recording precision)
        let t = (diff >> 16).clamp(-2560, 2560);
        let t = (t / 256) * 256;
        (t as i16, diff)
    }

    fn nearest(g: &mut Game, me: Id, want: &dyn Fn(&Game, Id) -> bool) -> Option<Id> {
        let mut best: Option<(i32, Id)> = None;
        for id in 0..g.level.mobjs.len() {
            if id == me || g.level.mobjs[id].removed || !want(g, id) { continue; }
            let (mx, my) = (g.level.mobjs[me].x, g.level.mobjs[me].y);
            let d = approx_distance(g.level.mobjs[id].x.wrapping_sub(mx), g.level.mobjs[id].y.wrapping_sub(my));
            if d > 1500 * FRACUNIT { continue; }
            if !g.check_sight(me, id) && !g.check_sight(id, me) { continue; }
            if best.map(|b| d < b.0).unwrap_or(true) { best = Some((d, id)); }
        }
        best.map(|b| b.1)
    }

    pub fn cmd(&mut self, g: &mut Game) -> TicCmd {
        let mut c = TicCmd::default();
        let p = g.consoleplayer;
        if g.gamestate != GameState::Level { if g.gametic % 2 == 0 { c.buttons = BT_USE; } return c; }
        let Some(body) = g.players[p].mo else { return c };
        if g.players[p].playerstate == PlayerState::Dead { if g.gametic % 2 == 0 { c.buttons = BT_USE; } return c; }
        self.toggle = !self.toggle;
        if let Some(host) = g.players[p].host {
            let at = *self.possessed_at.get_or_insert(g.gametic);
            if let Some(n) = self.param("cancel") { if g.gametic - at >= n && self.toggle { c.buttons |= BT_POSSESS; return c; } }
            if let Some(n) = self.param("save") { if g.gametic - at == n { c.buttons = BT_SPECIAL | BTS_SAVEGAME | (5 << BTS_SAVESHIFT); g.savedescription = "possession test".into(); return c; } }
            if self.has("wait") { return c; }
            if self.has("fight") {
                let target = Self::nearest(g, host, &|g, id| { let m = &g.level.mobjs[id]; m.flags & MF_COUNTS_AS_KILL != 0 && m.health > 0 && m.possessor.is_none() });
                if let Some(t) = target {
                    let (tx, ty) = (g.level.mobjs[t].x, g.level.mobjs[t].y);
                    let (turn, diff) = Self::turn_to(&g.level.mobjs[host], tx, ty);
                    c.angleturn = turn;
                    if diff.abs() < (1i64 << 27) { c.buttons |= BT_ATTACK; }
                    let d = approx_distance(tx.wrapping_sub(g.level.mobjs[host].x), ty.wrapping_sub(g.level.mobjs[host].y));
                    if d > 300 * FRACUNIT && diff.abs() < (1i64 << 29) { c.forwardmove = 50; }
                    return c;
                }
            }
            if self.has("walk") || self.has("fight") {
                c.forwardmove = 50;
                self.wander += 1;
                if self.wander % 70 < 10 { c.angleturn = 1280; }
                if self.has("use") && self.toggle { c.buttons |= BT_USE; }
            }
            return c;
        }
        if self.possessed_at.is_some() { self.possessed_at = None; self.ends += 1; }
        if self.ends > 0 && !self.has("again") { return c; }
        // weapon: chaingun, shotgun or pistol, whichever has ammo
        if g.gametic % 35 == 0 {
            let pl = &g.players[p];
            let w = if pl.weaponowned[WP_CHAINGUN] && pl.ammo[AM_CLIP] > 0 { WP_CHAINGUN } else if pl.weaponowned[WP_SHOTGUN] && pl.ammo[AM_SHELL] > 0 { WP_SHOTGUN } else { WP_PISTOL };
            if w != pl.readyweapon { c.buttons |= BT_CHANGE | ((w as u8) << BT_WEAPONSHIFT); return c; }
        }
        // hunting: find a possessable monster
        let kinds: Option<Vec<usize>> = self.plan.iter().find_map(|w| w.strip_prefix("kinds=").map(|v| v.split('/').filter_map(|x| x.parse().ok()).collect()));
        let target = Self::nearest(g, body, &|g, id| {
            let m = &g.level.mobjs[id];
            crate::game::possess::possessable(m.kind) && m.health > 0 && m.possessor.is_none()
                && kinds.as_ref().map(|k| k.contains(&m.kind)).unwrap_or(true)
        });
        if g.gametic % 50 == 0 { crate::evlog!("BOT tic {} hp {} target {:?}", g.gametic, g.players[p].health, target.map(|t| (t, g.level.mobjs[t].kind, g.level.mobjs[t].health))); }
        let target = target.or_else(|| {
            // walk toward the nearest wanted monster even without sight
            let me = &g.level.mobjs[body];
            let mut best: Option<(i32, Id)> = None;
            for (id, m) in g.level.mobjs.iter().enumerate() {
                if m.removed || m.health <= 0 || !crate::game::possess::possessable(m.kind) || m.possessor.is_some() { continue; }
                if let Some(k) = kinds.as_ref() { if !k.contains(&m.kind) { continue; } }
                let d = approx_distance(m.x.wrapping_sub(me.x), m.y.wrapping_sub(me.y));
                if best.map(|b| d < b.0).unwrap_or(true) { best = Some((d, id)); }
            }
            let (_, id) = best?;
            let (tx, ty) = (g.level.mobjs[id].x, g.level.mobjs[id].y);
            let pos = (me.x >> 16, me.y >> 16);
            if pos == self.lastpos { self.stuck += 1; } else { self.stuck = 0; }
            self.lastpos = pos;
            if self.stuck > 8 { self.wander = 25; self.stuck = 0; }
            None.or_else(|| { let _ = (tx, ty); None::<Id> }).or_else(|| { self.last_target = Some(id); None })
        });
        if target.is_none() {
            if let Some(id) = self.last_target.take() {
                let (tx, ty) = (g.level.mobjs[id].x, g.level.mobjs[id].y);
                let (turn, _) = Self::turn_to(&g.level.mobjs[body], tx, ty);
                if self.wander > 0 { self.wander -= 1; c.angleturn = 1280; c.forwardmove = 25; c.sidemove = 40; if g.gametic % 4 == 0 { c.buttons |= BT_USE; } }
                else { c.angleturn = turn; c.forwardmove = 50; }
                return c;
            }
        }
        let Some(t) = target else {
            // wander
            c.forwardmove = 25;
            self.wander += 1;
            if self.wander % 100 < 15 { c.angleturn = 1024; }
            return c;
        };
        let (tx, ty) = (g.level.mobjs[t].x, g.level.mobjs[t].y);
        let (mut turn, mut diff) = Self::turn_to(&g.level.mobjs[body], tx, ty);
        {
            // wide monsters are only found by a 64-unit aim near their edge (the aim meets the
            // object's diagonal, chapter 05), so aim beside the center when close
            let m = &g.level.mobjs[t];
            let me = &g.level.mobjs[body];
            let d = approx_distance(tx.wrapping_sub(me.x), ty.wrapping_sub(me.y));
            if m.radius >= 40 * FRACUNIT && d < 160 * FRACUNIT && m.health <= g.info.things[m.kind].spawnhealth / 2 {
                let a = point_to_angle2(me.x, me.y, tx, ty).wrapping_add(ANG90);
                let off = m.radius - 12 * FRACUNIT;
                let px = tx.wrapping_add(fmul(off, finecosine(fine(a))));
                let py = ty.wrapping_add(fmul(off, finesine(fine(a))));
                let r = Self::turn_to(me, px, py);
                turn = r.0; diff = r.1;
            }
        }
        c.angleturn = turn;
        let m = &g.level.mobjs[t];
        let half = g.info.things[m.kind].spawnhealth / 2;
        let d = approx_distance(tx.wrapping_sub(g.level.mobjs[body].x), ty.wrapping_sub(g.level.mobjs[body].y));
        if m.health > half {
            // wound it with the pistol / fist
            if diff.abs() < (1i64 << 25) && g.players[p].refire == 0 { c.buttons |= BT_ATTACK; }
            if d > 400 * FRACUNIT && diff.abs() < (1i64 << 29) { c.forwardmove = 40; }
        } else {
            if diff.abs() < (1i64 << 29) && d > 40 * FRACUNIT + m.radius { c.forwardmove = 50; }
            if d < 64 * FRACUNIT + m.radius && diff.abs() < (1i64 << 26) && self.toggle { c.buttons |= BT_POSSESS; }
        }
        c
    }
}
