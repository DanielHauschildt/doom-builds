//! Finale: text, end pictures and the cast (10 §6). Logic only; drawing in draw_ui.rs.
use crate::defs::*;
use crate::game::*;
use crate::info::*;

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum FinaleStage { #[default] Text, ArtScreen, Cast }

#[derive(Clone, Default, Debug)]
pub struct FinaleData {
    pub stage: FinaleStage,
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub castnum: usize,
    pub caststate: i32,
    pub casttics: i32,
    pub castframes: i32,
    pub castdeath: bool,
    pub castonmelee: bool,
    pub castattacking: bool,
    pub last_end_n: i32,
}

pub const CASTORDER: [(i32, usize); 17] = [
    (MT_ZOMBIEMAN, T_CAST_ZOMBIEMAN),
    (MT_SHOTGUN_GUY, T_CAST_SHOTGUN_GUY),
    (MT_CHAINGUNNER, T_CAST_CHAINGUNNER),
    (MT_IMP, T_CAST_IMP),
    (MT_DEMON, T_CAST_DEMON),
    (MT_LOST_SOUL, T_CAST_LOST_SOUL),
    (MT_CACODEMON, T_CAST_CACODEMON),
    (MT_HELL_KNIGHT, T_CAST_HELL_KNIGHT),
    (MT_BARON, T_CAST_BARON),
    (MT_ARACHNOTRON, T_CAST_ARACHNOTRON),
    (MT_PAIN_ELEMENTAL, T_CAST_PAIN_ELEMENTAL),
    (MT_REVENANT, T_CAST_REVENANT),
    (MT_MANCUBUS, T_CAST_MANCUBUS),
    (MT_ARCH_VILE, T_CAST_ARCH_VILE),
    (MT_SPIDER_MASTERMIND, T_CAST_SPIDER_MASTERMIND),
    (MT_CYBERDEMON, T_CAST_CYBERDEMON),
    (MT_PLAYER, T_CAST_PLAYER),
];

impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        let mut f = FinaleData::default();
        let (text, flat, key) = if self.mode == GameMode::Commercial {
            self.change_music(MUS_READ_M, true);
            let base = match self.mission { GameMission::Plutonia => T_FINALE_PLUTONIA_MAP06, GameMission::Tnt => T_FINALE_TNT_MAP06, _ => T_FINALE_MAP06 };
            match self.gamemap {
                6 => (base, "SLIME16", "BGFLAT06"),
                11 => (base + 1, "RROCK14", "BGFLAT11"),
                20 => (base + 2, "RROCK07", "BGFLAT20"),
                30 => (base + 3, "RROCK17", "BGFLAT30"),
                15 => (base + 4, "RROCK13", "BGFLAT15"),
                31 => (base + 5, "RROCK19", "BGFLAT31"),
                _ => (base, "F_SKY1", ""),
            }
        } else {
            self.change_music(MUS_VICTOR, true);
            match self.gameepisode {
                1 => (T_FINALE_E1, "FLOOR4_8", "BGFLATE1"),
                2 => (T_FINALE_E2, "SFLR6_1", "BGFLATE2"),
                3 => (T_FINALE_E3, "MFLR8_4", "BGFLATE3"),
                4 => (T_FINALE_E4, "MFLR8_3", "BGFLATE4"),
                _ => (T_FINALE_E1, "F_SKY1", ""),
            }
        };
        f.text = self.txt(text);
        f.flat = self.bgflats.get(key).cloned().unwrap_or_else(|| flat.to_string());
        self.ui.finale = f;
    }

    pub fn f_ticker(&mut self) {
        if self.mode == GameMode::Commercial && self.ui.finale.count > 50 {
            if (0..MAXPLAYERS).any(|i| self.players[i].cmd.buttons != 0) {
                if self.gamemap == 30 { self.f_start_cast(); } else { self.gameaction = GameAction::WorldDone; }
            }
        }
        self.ui.finale.count += 1;
        if self.ui.finale.stage == FinaleStage::Cast {
            self.f_cast_ticker();
            return;
        }
        if self.mode == GameMode::Commercial { return; }
        if self.ui.finale.stage == FinaleStage::Text && self.ui.finale.count > self.ui.finale.text.len() as i32 * 3 + 250 {
            self.ui.finale.count = 0;
            self.ui.finale.stage = FinaleStage::ArtScreen;
            self.ui.force_wipe = true;
            if self.gameepisode == 3 { self.change_music(MUS_BUNNY, false); }
        }
    }

    fn f_start_cast(&mut self) {
        self.ui.force_wipe = true;
        let f = &mut self.ui.finale;
        f.castnum = 0;
        f.caststate = self.mobjinfo[CASTORDER[0].0 as usize].seestate;
        f.casttics = self.states[f.caststate as usize].tics;
        f.castdeath = false;
        f.stage = FinaleStage::Cast;
        f.castframes = 0;
        f.castonmelee = false;
        f.castattacking = false;
        self.change_music(MUS_EVIL, true);
    }

    fn f_cast_ticker(&mut self) {
        self.ui.finale.casttics -= 1;
        if self.ui.finale.casttics > 0 { return; }
        let cur = self.ui.finale.caststate;
        let mut stop_attack = false;
        if self.states[cur as usize].tics == -1 || self.states[cur as usize].next == 0 {
            let f = &mut self.ui.finale;
            f.castnum = (f.castnum + 1) % CASTORDER.len();
            f.castdeath = false;
            let info = self.mobjinfo[CASTORDER[f.castnum].0 as usize];
            f.caststate = info.seestate;
            f.castframes = 0;
            if info.seesound != 0 { self.start_sound(SoundOrigin::None, info.seesound); }
        } else if cur == S_PLAYER_ATTACK_1 {
            stop_attack = true;
        } else {
            let st = self.states[cur as usize].next;
            self.ui.finale.caststate = st;
            self.ui.finale.castframes += 1;
            let sfx = match st {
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
            };
            if sfx != 0 { self.start_sound(SoundOrigin::None, sfx); }
        }
        let info = self.mobjinfo[CASTORDER[self.ui.finale.castnum].0 as usize];
        if !stop_attack {
            let f = &mut self.ui.finale;
            if f.castframes == 12 {
                f.castattacking = true;
                f.caststate = if f.castonmelee { info.meleestate } else { info.missilestate };
                f.castonmelee = !f.castonmelee;
                if f.caststate == 0 {
                    f.caststate = if f.castonmelee { info.meleestate } else { info.missilestate };
                }
            }
            if f.castattacking && (f.castframes == 24 || f.caststate == info.seestate) { stop_attack = true; }
        }
        let f = &mut self.ui.finale;
        if stop_attack {
            f.castattacking = false;
            f.castframes = 0;
            f.caststate = info.seestate;
        }
        f.casttics = self.states[f.caststate as usize].tics;
        if f.casttics == -1 { f.casttics = 15; }
    }

    /// A key went down during the finale. Returns true if used.
    pub fn f_responder_key(&mut self) -> bool {
        if self.ui.finale.stage != FinaleStage::Cast { return false; }
        if self.ui.finale.castdeath { return true; }
        let info = self.mobjinfo[CASTORDER[self.ui.finale.castnum].0 as usize];
        let f = &mut self.ui.finale;
        f.castdeath = true;
        f.caststate = info.deathstate;
        f.casttics = self.states[f.caststate as usize].tics;
        f.castframes = 0;
        f.castattacking = false;
        if info.deathsound != 0 { self.start_sound(SoundOrigin::None, info.deathsound); }
        true
    }
}
