// Finale (chapter 10 §6): text, end pictures, cast. Logic; drawing in the renderer's UI part.
use crate::data::*;
use crate::defs::*;
use crate::game::*;
use crate::sound::Origin;

pub const CASTORDER: [(&str, i32); 17] = [
    ("cast zombieman", MT_ZOMBIEMAN),
    ("cast shotgun guy", MT_SHOTGUN_GUY),
    ("cast chaingunner", MT_CHAINGUNNER),
    ("cast imp", MT_IMP),
    ("cast demon", MT_DEMON),
    ("cast lost soul", MT_LOST_SOUL),
    ("cast cacodemon", MT_CACODEMON),
    ("cast hell knight", MT_HELL_KNIGHT),
    ("cast baron", MT_BARON),
    ("cast arachnotron", MT_ARACHNOTRON),
    ("cast pain elemental", MT_PAIN_ELEMENTAL),
    ("cast revenant", MT_REVENANT),
    ("cast mancubus", MT_MANCUBUS),
    ("cast arch-vile", MT_ARCH_VILE),
    ("cast spider mastermind", MT_SPIDER_MASTERMIND),
    ("cast cyberdemon", MT_CYBERDEMON),
    ("cast player", MT_PLAYER),
];

pub struct FinaleState {
    pub stage: i32,
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub castnum: usize,
    pub caststate: i32,
    pub casttics: i32,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: i32,
    pub castattacking: bool,
    pub laststage: i32, // bunny scroll end picture number shown last
}

impl FinaleState {
    pub fn new() -> Self {
        FinaleState {
            stage: 0,
            count: 0,
            text: String::new(),
            flat: String::new(),
            castnum: 0,
            caststate: 0,
            casttics: 0,
            castdeath: false,
            castframes: 0,
            castonmelee: 0,
            castattacking: false,
            laststage: 0,
        }
    }
}

pub fn start(g: &mut G) {
    g.gameaction = GameAction::Nothing;
    g.gamestate = GameState::Finale;
    g.viewactive = false;
    g.automapactive = false;
    let (key, flat, bg) = if g.commercial {
        g.start_music(MUS_READ_M, true);
        match g.gamemap {
            6 => ("finale MAP06", "SLIME16", "BGFLAT06"),
            11 => ("finale MAP11", "RROCK14", "BGFLAT11"),
            20 => ("finale MAP20", "RROCK07", "BGFLAT20"),
            30 => ("finale MAP30", "RROCK17", "BGFLAT30"),
            15 => ("finale MAP15", "RROCK13", "BGFLAT15"),
            31 => ("finale MAP31", "RROCK19", "BGFLAT31"),
            _ => ("finale MAP06", "SLIME16", "BGFLAT06"),
        }
    } else {
        g.start_music(MUS_VICTOR, true);
        match g.gameepisode {
            1 => ("finale E1", "FLOOR4_8", "BGFLATE1"),
            2 => ("finale E2", "SFLR6_1", "BGFLATE2"),
            3 => ("finale E3", "MFLR8_4", "BGFLATE3"),
            4 => ("finale E4", "MFLR8_3", "BGFLATE4"),
            _ => ("finale E1", "FLOOR4_8", "BGFLATE1"),
        }
    };
    let flat = g.t.bgflats.get(bg).cloned().unwrap_or_else(|| flat.to_string());
    let text = g.text(key);
    let f = &mut g.ui.finale;
    f.text = text;
    f.flat = flat;
    f.stage = 0;
    f.count = 0;
}

fn start_cast(g: &mut G) {
    g.wipegamestate = -1;
    let f = &mut g.ui.finale;
    f.castnum = 0;
    f.caststate = g.t.mobjinfo[CASTORDER[0].1 as usize].seestate;
    f.casttics = g.t.states[f.caststate as usize].tics;
    f.castdeath = false;
    f.stage = 2;
    f.castframes = 0;
    f.castonmelee = 0;
    f.castattacking = false;
    g.start_music(MUS_EVIL, true);
}

fn cast_sound(st: i32) -> i32 {
    match st {
        154 => SFX_DSHTGN,
        185 => SFX_PISTOL,
        218 => SFX_SHOTGN,
        256 => SFX_VILATK,
        336 => SFX_SKESWG,
        338 => SFX_SKEPCH,
        340 => SFX_SKEATK,
        377 | 380 | 383 => SFX_FIRSHT,
        417 | 418 | 419 => SFX_SHOTGN,
        454 => SFX_CLAW,
        486 => SFX_SGTATK,
        505 | 538 | 567 => SFX_FIRSHT,
        590 => SFX_SKLATK,
        616 | 617 => SFX_SHOTGN,
        648 => SFX_PLASMA,
        685 | 687 | 689 => SFX_RLAUNC,
        710 => SFX_SKLATK,
        _ => 0,
    }
}

fn cast_ticker(g: &mut G) {
    g.ui.finale.casttics -= 1;
    if g.ui.finale.casttics > 0 {
        return;
    }
    let cur = g.t.states[g.ui.finale.caststate as usize];
    let mut stopattack = false;
    if cur.tics == -1 || cur.next == 0 {
        let f = &mut g.ui.finale;
        f.castnum += 1;
        f.castdeath = false;
        if f.castnum >= CASTORDER.len() {
            f.castnum = 0;
        }
        let info = g.t.mobjinfo[CASTORDER[f.castnum].1 as usize];
        if info.seesound != 0 {
            g.start_sound(Origin::None, info.seesound);
        }
        let f = &mut g.ui.finale;
        f.caststate = info.seestate;
        f.castframes = 0;
    } else if g.ui.finale.caststate == S_PLAYER_ATTACK_1 {
        stopattack = true;
    } else {
        let st = cur.next;
        g.ui.finale.caststate = st;
        g.ui.finale.castframes += 1;
        let s = cast_sound(st);
        if s != 0 {
            g.start_sound(Origin::None, s);
        }
    }
    let info = g.t.mobjinfo[CASTORDER[g.ui.finale.castnum].1 as usize];
    let f = &mut g.ui.finale;
    if !stopattack {
        if f.castframes == 12 {
            f.castattacking = true;
            f.caststate = if f.castonmelee != 0 { info.meleestate } else { info.missilestate };
            f.castonmelee ^= 1;
            if f.caststate == 0 {
                f.caststate = if f.castonmelee != 0 { info.meleestate } else { info.missilestate };
            }
        }
    }
    if stopattack || (f.castattacking && (f.castframes == 24 || f.caststate == info.seestate)) {
        f.castattacking = false;
        f.castframes = 0;
        f.caststate = info.seestate;
    }
    f.casttics = g.t.states[f.caststate as usize].tics;
    if f.casttics == -1 {
        f.casttics = 15;
    }
}

/// A key went down during the cast.
pub fn cast_key(g: &mut G) -> bool {
    if g.ui.finale.stage != 2 {
        return false;
    }
    if g.ui.finale.castdeath {
        return true;
    }
    let info = g.t.mobjinfo[CASTORDER[g.ui.finale.castnum].1 as usize];
    let f = &mut g.ui.finale;
    f.castdeath = true;
    f.caststate = info.deathstate;
    f.casttics = g.t.states[f.caststate as usize].tics;
    f.castframes = 0;
    f.castattacking = false;
    if info.deathsound != 0 {
        g.start_sound(Origin::None, info.deathsound);
    }
    true
}

pub fn ticker(g: &mut G) {
    if g.commercial && g.ui.finale.count > 50 {
        let any = (0..MAXPLAYERS).any(|i| g.players[i].cmd.buttons != 0);
        if any {
            if g.gamemap == 30 {
                start_cast(g);
            } else {
                g.gameaction = GameAction::WorldDone;
            }
        }
    }
    g.ui.finale.count += 1;
    if g.ui.finale.stage == 2 {
        cast_ticker(g);
        return;
    }
    if g.commercial {
        return;
    }
    let f = &mut g.ui.finale;
    if f.stage == 0 && f.count > f.text.len() as i32 * 3 + 250 {
        f.count = 0;
        f.stage = 1;
        f.laststage = 0;
        g.wipegamestate = -1;
        if g.gameepisode == 3 {
            g.start_music(MUS_BUNNY, true);
        }
    }
}

pub fn responder(g: &mut G, ev: crate::input::Event) -> bool {
    if g.ui.finale.stage == 2 {
        if let crate::input::Event::KeyDown(_) = ev {
            return cast_key(g);
        }
    }
    false
}
