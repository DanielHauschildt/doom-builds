// Per-tic state of status bar and messages (chapter 10 §1.4, §2.2).
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;

#[derive(Clone, Debug)]
pub struct HudState {
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    pub lastattackdown: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; 9],
    pub keyboxes: [i32; 3],
    pub fragscount: i32,
    // messages
    pub message_on: bool,
    pub message_text: String,
    pub message_counter: i32,
    pub nottobe: bool,
    pub dontfuck: bool,
    pub show_messages: bool,
    pub automap_hides_view: bool,
}

impl HudState {
    pub fn new() -> HudState {
        HudState {
            faceindex: 0,
            facecount: 0,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            oldweaponsowned: [false; 9],
            keyboxes: [-1; 3],
            fragscount: 0,
            message_on: false,
            message_text: String::new(),
            message_counter: 0,
            nottobe: false,
            dontfuck: false,
            show_messages: true,
            automap_hides_view: false,
        }
    }
}

const ST_FACESTRIDE: i32 = 8;
const ST_TURNOFFSET: i32 = 3;
const ST_OUCHOFFSET: i32 = 5;
const ST_EVILGRINOFFSET: i32 = 6;
const ST_RAMPAGEOFFSET: i32 = 7;
pub const ST_GODFACE: i32 = 40;
pub const ST_DEADFACE: i32 = 41;

impl Game {
    /// The local player's body was created (ST_Start, HU_Start).
    pub fn hud_player_spawned(&mut self) {
        let p = &self.players[self.consoleplayer];
        let h = &mut self.hud;
        h.faceindex = 0;
        h.oldhealth = -1;
        h.oldweaponsowned = p.weaponowned;
        h.keyboxes = [-1; 3];
        h.message_on = false;
        h.message_text.clear();
        h.nottobe = false;
        h.dontfuck = false;
        self.players[self.consoleplayer].message = None;
    }

    fn pain_offset(health: i32) -> i32 {
        let h = health.min(100);
        ST_FACESTRIDE * (((100 - h) * 5) / 101)
    }

    /// Status bar and messages, once per tic of a level.
    pub fn hud_tick(&mut self) {
        let rnd = self.m_random_face();
        let cp = self.consoleplayer;
        let p = &self.players[cp];
        let h = &mut self.hud;
        // keys
        for i in 0..3 {
            h.keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] {
                h.keyboxes[i] = i as i32 + 3;
            }
        }
        // face
        if h.priority < 10 && p.health == 0 {
            h.priority = 9;
            h.faceindex = ST_DEADFACE;
            h.facecount = 1;
        }
        if h.priority < 9 && p.bonuscount != 0 {
            let mut grin = false;
            for i in 0..9 {
                if h.oldweaponsowned[i] != p.weaponowned[i] {
                    grin = true;
                    h.oldweaponsowned[i] = p.weaponowned[i];
                }
            }
            if grin {
                h.priority = 8;
                h.facecount = 70;
                h.faceindex = Self::pain_offset(p.health) + ST_EVILGRINOFFSET;
            }
        }
        if h.priority < 8 && p.damagecount != 0 && p.attacker != NONE && p.attacker != p.mo {
            h.priority = 7;
            if p.health - h.oldhealth > 20 {
                h.facecount = 35;
                h.faceindex = Self::pain_offset(p.health) + ST_OUCHOFFSET;
            } else {
                let mo = &self.mobjs[p.mo as usize];
                let at = &self.mobjs[p.attacker as usize];
                let badguyangle = point_to_angle2(mo.x, mo.y, at.x, at.y);
                let (diffang, i) = if badguyangle > mo.angle {
                    let d = badguyangle.wrapping_sub(mo.angle);
                    (d, d > ANG180)
                } else {
                    let d = mo.angle.wrapping_sub(badguyangle);
                    (d, d <= ANG180)
                };
                h.facecount = 35;
                h.faceindex = Self::pain_offset(p.health);
                if diffang < ANG45 {
                    h.faceindex += ST_RAMPAGEOFFSET;
                } else if i {
                    h.faceindex += ST_TURNOFFSET;
                } else {
                    h.faceindex += ST_TURNOFFSET + 1;
                }
            }
        }
        if h.priority < 7 && p.damagecount != 0 {
            if p.health - h.oldhealth > 20 {
                h.priority = 7;
                h.facecount = 35;
                h.faceindex = Self::pain_offset(p.health) + ST_OUCHOFFSET;
            } else {
                h.priority = 6;
                h.facecount = 35;
                h.faceindex = Self::pain_offset(p.health) + ST_RAMPAGEOFFSET;
            }
        }
        if h.priority < 6 {
            if p.attackdown {
                if h.lastattackdown == -1 {
                    h.lastattackdown = 70;
                } else {
                    h.lastattackdown -= 1;
                    if h.lastattackdown == 0 {
                        h.priority = 5;
                        h.faceindex = Self::pain_offset(p.health) + ST_RAMPAGEOFFSET;
                        h.facecount = 1;
                        h.lastattackdown = 1;
                    }
                }
            } else {
                h.lastattackdown = -1;
            }
        }
        if h.priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
            h.priority = 4;
            h.faceindex = ST_GODFACE;
            h.facecount = 1;
        }
        if h.facecount == 0 {
            h.faceindex = Self::pain_offset(p.health) + rnd % 3;
            h.facecount = 17;
            h.priority = 0;
        }
        h.facecount -= 1;
        // frags
        let mut f = 0;
        for i in 0..4 {
            if i != cp {
                f += p.frags[i];
            } else {
                f -= p.frags[i];
            }
        }
        h.fragscount = f;
        h.oldhealth = p.health;
        // messages
        if h.message_counter != 0 {
            h.message_counter -= 1;
            if h.message_counter == 0 {
                h.message_on = false;
                h.nottobe = false;
            }
        }
        if h.show_messages || h.dontfuck {
            let has = self.players[cp].message.is_some();
            if has && (!h.nottobe || h.dontfuck) {
                let m = self.players[cp].message.take().unwrap();
                h.message_text = m;
                h.message_on = true;
                h.message_counter = 140;
                h.nottobe = h.dontfuck;
                h.dontfuck = false;
            }
        }
    }
}
