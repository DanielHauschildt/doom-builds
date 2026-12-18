// Status bar state and face logic (chapter 10 §1).
use crate::defs::*;
use crate::fixed::*;
use crate::game::G;

pub struct StState {
    pub firsttime: bool,
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    pub lastattackdown: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; NUMWEAPONS],
    pub keyboxes: [i32; 3],
    pub fragscount: i32,
    pub randomnumber: i32,
    pub palette: i32,
    // widget memory
    pub arms_old: [i32; 6],
    pub face_old: i32,
    pub keys_old: [i32; 3],
    pub armsbg_old: bool,
    pub statusbaron: bool,
    pub fullscreen: bool,
}

impl StState {
    pub fn new() -> Self {
        StState {
            firsttime: true,
            faceindex: 0,
            facecount: 0,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            oldweaponsowned: [false; NUMWEAPONS],
            keyboxes: [-1; 3],
            fragscount: 0,
            randomnumber: 0,
            palette: -1,
            arms_old: [-1; 6],
            face_old: -1,
            keys_old: [-1; 3],
            armsbg_old: false,
            statusbaron: true,
            fullscreen: false,
        }
    }
}

/// The local player's body was created.
pub fn start(g: &mut G) {
    let cp = g.consoleplayer;
    let owned = g.players[cp].weaponowned;
    let s = &mut g.ui.st;
    s.firsttime = true;
    s.statusbaron = true;
    s.faceindex = 0;
    s.palette = -1;
    g.ui.palette = 0;
    s.oldhealth = -1;
    s.oldweaponsowned = owned;
    s.keyboxes = [-1; 3];
    s.arms_old = [-1; 6];
    s.face_old = -1;
    s.keys_old = [-1; 3];
    s.armsbg_old = false;
}

fn calc_pain_offset(health: i32) -> i32 {
    let h = if health > 100 { 100 } else { health };
    8 * (((100 - h) * 5) / 101)
}

pub fn ticker(g: &mut G) {
    g.ui.st.randomnumber = g.rng.m_random();
    let cp = g.consoleplayer;
    for i in 0..3 {
        let p = &g.players[cp];
        let mut k = if p.cards[i] { i as i32 } else { -1 };
        if p.cards[i + 3] {
            k = i as i32 + 3;
        }
        g.ui.st.keyboxes[i] = k;
    }
    update_face(g);
    let p = &g.players[cp];
    let mut f = 0;
    for i in 0..MAXPLAYERS {
        if i != cp {
            f += p.frags[i];
        } else {
            f -= p.frags[i];
        }
    }
    g.ui.st.fragscount = f;
    g.ui.st.oldhealth = g.players[cp].health;
}

fn update_face(g: &mut G) {
    let cp = g.consoleplayer;
    let p = &g.players[cp];
    let s = &mut g.ui.st;
    let health = p.health;
    if s.priority < 10 && health == 0 {
        s.priority = 9;
        s.faceindex = 41;
        s.facecount = 1;
    }
    if s.priority < 9 && p.bonuscount != 0 {
        let mut grin = false;
        for i in 0..NUMWEAPONS {
            if s.oldweaponsowned[i] != p.weaponowned[i] {
                grin = true;
                s.oldweaponsowned[i] = p.weaponowned[i];
            }
        }
        if grin {
            s.priority = 8;
            s.facecount = 70;
            s.faceindex = calc_pain_offset(health) + 6;
        }
    }
    if s.priority < 8 && p.damagecount != 0 && p.attacker != NONE && p.attacker != p.mo {
        s.priority = 7;
        if health - s.oldhealth > 20 {
            s.facecount = 35;
            s.faceindex = calc_pain_offset(health) + 5;
        } else {
            let mo = &g.mobjs[p.mo as usize];
            let at = &g.mobjs[p.attacker as usize];
            let bad = point_to_angle2(mo.x, mo.y, at.x, at.y);
            let (diff, i) = if bad > mo.angle {
                let d = bad.wrapping_sub(mo.angle);
                (d, d > ANG180)
            } else {
                let d = mo.angle.wrapping_sub(bad);
                (d, d <= ANG180)
            };
            s.facecount = 35;
            s.faceindex = calc_pain_offset(health);
            if diff < ANG45 {
                s.faceindex += 7;
            } else if i {
                s.faceindex += 3;
            } else {
                s.faceindex += 4;
            }
        }
    }
    if s.priority < 7 && p.damagecount != 0 {
        if health - s.oldhealth > 20 {
            s.priority = 7;
            s.facecount = 35;
            s.faceindex = calc_pain_offset(health) + 5;
        } else {
            s.priority = 6;
            s.facecount = 35;
            s.faceindex = calc_pain_offset(health) + 7;
        }
    }
    if s.priority < 6 {
        if p.attackdown {
            if s.lastattackdown == -1 {
                s.lastattackdown = 70;
            } else {
                s.lastattackdown -= 1;
                if s.lastattackdown == 0 {
                    s.priority = 5;
                    s.faceindex = calc_pain_offset(health) + 7;
                    s.facecount = 1;
                    s.lastattackdown = 1;
                }
            }
        } else {
            s.lastattackdown = -1;
        }
    }
    if s.priority < 5 && ((p.cheats & CF_GODMODE) != 0 || p.powers[PW_INVULNERABILITY] != 0) {
        s.priority = 4;
        s.faceindex = 40;
        s.facecount = 1;
    }
    if s.facecount == 0 {
        s.faceindex = calc_pain_offset(health) + (s.randomnumber % 3);
        s.facecount = 17;
        s.priority = 0;
    }
    s.facecount -= 1;
}
