// Finale (f_finale.c), spec ch10 §10.6
use crate::defs::*;
use crate::game::*;
use crate::info::*;

#[derive(Clone, Default, Debug)]
pub struct FinaleState {
    pub stage: i32,
    pub count: i32,
    pub flat: String,
    pub text: String,
    pub castnum: usize,
    pub caststate: i32,
    pub casttics: i32,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: i32,
    pub castattacking: bool,
    pub laststage: i32,
}

pub const CASTORDER: [(&str, i32); 17] = [
    ("CC_ZOMBIE", MT_POSSESSED), ("CC_SHOTGUN", MT_SHOTGUY), ("CC_HEAVY", MT_CHAINGUY), ("CC_IMP", MT_TROOP),
    ("CC_DEMON", MT_SERGEANT), ("CC_LOST", MT_SKULL), ("CC_CACO", MT_HEAD), ("CC_HELL", MT_KNIGHT),
    ("CC_BARON", MT_BRUISER), ("CC_ARACH", MT_BABY), ("CC_PAIN", MT_PAIN), ("CC_REVEN", MT_UNDEAD),
    ("CC_MANCU", MT_FATSO), ("CC_ARCH", MT_VILE), ("CC_SPIDER", MT_SPIDER), ("CC_CYBER", MT_CYBORG),
    ("CC_HERO", MT_PLAYER),
];

impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        let (flat, text, mus) = match self.gamemode {
            GameMode::Shareware | GameMode::Registered | GameMode::Retail => {
                let (f, t) = match self.gameepisode {
                    1 => ("FLOOR4_8", "E1TEXT"), 2 => ("SFLR6_1", "E2TEXT"), 3 => ("MFLR8_4", "E3TEXT"), 4 => ("MFLR8_3", "E4TEXT"),
                    _ => ("FLOOR4_8", "E1TEXT"),
                };
                (f, t, mus_victor)
            }
            GameMode::Commercial => {
                let (f, t) = match self.gamemap {
                    6 => ("SLIME16", "C1TEXT"), 11 => ("RROCK14", "C2TEXT"), 20 => ("RROCK07", "C3TEXT"),
                    30 => ("RROCK17", "C4TEXT"), 15 => ("RROCK13", "C5TEXT"), 31 => ("RROCK19", "C6TEXT"),
                    _ => ("SLIME16", "C1TEXT"),
                };
                (f, t, mus_read_m)
            }
            _ => ("F_SKY1", "C1TEXT", mus_read_m),
        };
        self.s_change_music(mus, true);
        self.fin.flat = flat.to_string();
        self.fin.text = self.text(text);
        self.fin.stage = 0;
        self.fin.count = 0;
    }

    pub fn f_ticker(&mut self) {
        if self.gamemode == GameMode::Commercial && self.fin.count > 50 {
            let mut any = false;
            for i in 0..MAXPLAYERS { if self.players[i].cmd.buttons != 0 { any = true; break; } }
            if any {
                if self.gamemap == 30 { self.f_start_cast(); } else { self.gameaction = GameAction::WorldDone; }
            }
        }
        self.fin.count += 1;
        if self.fin.stage == 2 { self.f_cast_ticker(); return; }
        if self.gamemode == GameMode::Commercial { return; }
        if self.fin.stage == 0 && self.fin.count > self.fin.text.len() as i32 * 3 + 250 {
            self.fin.count = 0;
            self.fin.stage = 1;
            self.wipegamestate = -1;
            if self.gameepisode == 3 { self.s_start_music(mus_bunny); }
        }
    }

    fn cast_type(&self) -> usize { CASTORDER[self.fin.castnum].1 as usize }

    pub fn f_start_cast(&mut self) {
        self.wipegamestate = -1;
        self.fin.castnum = 0;
        self.fin.caststate = self.mobjinfo[self.cast_type()].seestate;
        self.fin.casttics = self.states[self.fin.caststate as usize].tics;
        self.fin.castdeath = false;
        self.fin.stage = 2;
        self.fin.castframes = 0;
        self.fin.castonmelee = 0;
        self.fin.castattacking = false;
        self.s_change_music(mus_evil, true);
    }

    fn cast_sound(st: i32) -> i32 {
        match st {
            S_PLAY_ATK1 => sfx_dshtgn,
            S_POSS_ATK2 => sfx_pistol,
            S_SPOS_ATK2 => sfx_shotgn,
            S_VILE_ATK2 => sfx_vilatk,
            S_SKEL_FIST2 => sfx_skeswg,
            S_SKEL_FIST4 => sfx_skepch,
            S_SKEL_MISS2 => sfx_skeatk,
            S_FATT_ATK8 | S_FATT_ATK5 | S_FATT_ATK2 => sfx_firsht,
            S_CPOS_ATK2 | S_CPOS_ATK3 | S_CPOS_ATK4 => sfx_shotgn,
            S_TROO_ATK3 => sfx_claw,
            S_SARG_ATK2 => sfx_sgtatk,
            S_BOSS_ATK2 | S_BOS2_ATK2 | S_HEAD_ATK2 => sfx_firsht,
            S_SKULL_ATK2 => sfx_sklatk,
            S_SPID_ATK2 | S_SPID_ATK3 => sfx_shotgn,
            S_BSPI_ATK2 => sfx_plasma,
            S_CYBER_ATK2 | S_CYBER_ATK4 | S_CYBER_ATK6 => sfx_rlaunc,
            S_PAIN_ATK3 => sfx_sklatk,
            _ => 0,
        }
    }

    fn f_cast_ticker(&mut self) {
        self.fin.casttics -= 1;
        if self.fin.casttics > 0 { return; }
        let cs = self.states[self.fin.caststate as usize];
        let mut stopattack = false;
        if cs.tics == -1 || cs.nextstate == S_NULL {
            self.fin.castnum += 1;
            self.fin.castdeath = false;
            if self.fin.castnum >= CASTORDER.len() { self.fin.castnum = 0; }
            let info = self.mobjinfo[self.cast_type()];
            if info.seesound != 0 { self.start_sound(SoundOrigin::None, info.seesound); }
            self.fin.caststate = info.seestate;
            self.fin.castframes = 0;
        } else {
            if self.fin.caststate == S_PLAY_ATK1 {
                stopattack = true;
            } else {
                let st = cs.nextstate;
                self.fin.caststate = st;
                self.fin.castframes += 1;
                let sfx = Self::cast_sound(st);
                if sfx != 0 { self.start_sound(SoundOrigin::None, sfx); }
            }
        }
        let info = self.mobjinfo[self.cast_type()];
        if !stopattack {
            if self.fin.castframes == 12 {
                self.fin.castattacking = true;
                self.fin.caststate = if self.fin.castonmelee != 0 { info.meleestate } else { info.missilestate };
                self.fin.castonmelee ^= 1;
                if self.fin.caststate == S_NULL {
                    self.fin.caststate = if self.fin.castonmelee != 0 { info.meleestate } else { info.missilestate };
                }
            }
            if self.fin.castattacking && (self.fin.castframes == 24 || self.fin.caststate == info.seestate) {
                stopattack = true;
            }
        }
        if stopattack {
            self.fin.castattacking = false;
            self.fin.castframes = 0;
            self.fin.caststate = info.seestate;
        }
        self.fin.casttics = self.states[self.fin.caststate as usize].tics;
        if self.fin.casttics == -1 { self.fin.casttics = 15; }
    }

    /// Keydown during the cast; returns true if eaten.
    pub fn f_cast_responder(&mut self) -> bool {
        if self.fin.stage != 2 { return false; }
        if self.fin.castdeath { return true; }
        self.fin.castdeath = true;
        let info = self.mobjinfo[self.cast_type()];
        self.fin.caststate = info.deathstate;
        self.fin.casttics = self.states[self.fin.caststate as usize].tics;
        self.fin.castframes = 0;
        self.fin.castattacking = false;
        if info.deathsound != 0 { self.start_sound(SoundOrigin::None, info.deathsound); }
        true
    }
}
