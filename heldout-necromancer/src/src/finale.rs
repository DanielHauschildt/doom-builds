//! Finale: text screens, art screens, bunny scroll, cast call (spec ch10 §10.6).
use crate::game::*;
use crate::tables::*;
use crate::video::{draw_patch, glyph, Patch};

#[derive(Default)]
pub struct Finale {
    pub stage: i32,
    count: i32,
    flat: &'static str,
    text: String,
    laststage: i32,
    castnum: usize,
    caststate: usize,
    casttics: i32,
    castdeath: bool,
    castframes: i32,
    castonmelee: bool,
    castattacking: bool,
}

const CAST: [(&str, usize); 17] = [
    ("CC_ZOMBIE", MT_POSSESSED),
    ("CC_SHOTGUN", MT_SHOTGUY),
    ("CC_HEAVY", MT_CHAINGUY),
    ("CC_IMP", MT_TROOP),
    ("CC_DEMON", MT_SERGEANT),
    ("CC_LOST", MT_SKULL),
    ("CC_CACO", MT_HEAD),
    ("CC_HELL", MT_KNIGHT),
    ("CC_BARON", MT_BRUISER),
    ("CC_ARACH", MT_BABY),
    ("CC_PAIN", MT_PAIN),
    ("CC_REVEN", MT_UNDEAD),
    ("CC_MANCU", MT_FATSO),
    ("CC_ARCH", MT_VILE),
    ("CC_SPIDER", MT_SPIDER),
    ("CC_CYBER", MT_CYBORG),
    ("CC_HERO", MT_PLAYER),
];

fn cast_sound(st: usize) -> usize {
    match st {
        S_PLAY_ATK1 => sfx_dshtgn,
        S_POSS_ATK2 => sfx_pistol,
        S_SPOS_ATK2 | S_CPOS_ATK2 | S_CPOS_ATK3 | S_CPOS_ATK4 | S_SPID_ATK2 | S_SPID_ATK3 => sfx_shotgn,
        S_VILE_ATK2 => sfx_vilatk,
        S_SKEL_FIST2 => sfx_skeswg,
        S_SKEL_FIST4 => sfx_skepch,
        S_SKEL_MISS2 => sfx_skeatk,
        S_FATT_ATK8 | S_FATT_ATK5 | S_FATT_ATK2 | S_BOSS_ATK2 | S_BOS2_ATK2 | S_HEAD_ATK2 => sfx_firsht,
        S_TROO_ATK3 => sfx_claw,
        S_SARG_ATK2 => sfx_sgtatk,
        S_SKULL_ATK2 | S_PAIN_ATK3 => sfx_sklatk,
        S_BSPI_ATK2 => sfx_plasma,
        S_CYBER_ATK2 | S_CYBER_ATK4 | S_CYBER_ATK6 => sfx_rlaunc,
        _ => 0,
    }
}

impl Game {
    pub fn f_start(&mut self) {
        self.gameaction = Ga::Nothing;
        self.gamestate = Gs::Finale;
        self.viewactive = false;
        self.am.active = false;
        let (flat, text) = if self.commercial() {
            match self.gamemap {
                6 => ("SLIME16", "1"),
                11 => ("RROCK14", "2"),
                20 => ("RROCK07", "3"),
                30 => ("RROCK17", "4"),
                15 => ("RROCK13", "5"),
                31 => ("RROCK19", "6"),
                _ => ("F_SKY1", "1"),
            }
        } else {
            match self.gameepisode {
                1 => ("FLOOR4_8", "E1TEXT"),
                2 => ("SFLR6_1", "E2TEXT"),
                3 => ("MFLR8_4", "E3TEXT"),
                4 => ("MFLR8_3", "E4TEXT"),
                _ => ("F_SKY1", "C1TEXT"),
            }
        };
        let name = if self.commercial() {
            let p = match self.mission {
                Mission::Plut => "P",
                Mission::Tnt => "T",
                _ => "C",
            };
            format!("{p}{text}TEXT")
        } else {
            text.to_string()
        };
        self.s_change_music(if self.commercial() { mus_read_m } else { mus_victor }, true);
        self.fin.flat = flat;
        self.fin.text = self.s(&name);
        self.fin.stage = 0;
        self.fin.count = 0;
    }

    pub fn f_ticker(&mut self) {
        if self.commercial() && self.fin.count > 50 && self.players.iter().any(|p| p.cmd.buttons != 0) {
            if self.gamemap == 30 {
                self.f_start_cast();
            } else {
                self.gameaction = Ga::WorldDone;
            }
        }
        self.fin.count += 1;
        if self.fin.stage == 2 {
            self.f_cast_ticker();
            return;
        }
        if self.commercial() {
            return;
        }
        if self.fin.stage == 0 && self.fin.count > self.fin.text.len() as i32 * 3 + 250 {
            self.fin.count = 0;
            self.fin.stage = 1;
            self.wipegamestate = None;
            if self.gameepisode == 3 {
                self.s_change_music(mus_bunny, false);
            }
        }
    }

    fn f_start_cast(&mut self) {
        self.wipegamestate = None;
        let st = self.mobjinfo[CAST[0].1].seestate;
        let f = &mut self.fin;
        f.castnum = 0;
        f.caststate = st;
        f.casttics = self.states[st].tics;
        f.castdeath = false;
        f.stage = 2;
        f.castframes = 0;
        f.castonmelee = false;
        f.castattacking = false;
        self.s_change_music(mus_evil, true);
    }

    fn f_cast_ticker(&mut self) {
        self.fin.casttics -= 1;
        if self.fin.casttics > 0 {
            return;
        }
        let cur = self.states[self.fin.caststate];
        let mut stop = false;
        if cur.tics == -1 || cur.next == S_NULL {
            self.fin.castnum = (self.fin.castnum + 1) % CAST.len();
            self.fin.castdeath = false;
            let info = self.mobjinfo[CAST[self.fin.castnum].1];
            if info.seesound != 0 {
                self.s_start(Org::Null, info.seesound);
            }
            self.fin.caststate = info.seestate;
            self.fin.castframes = 0;
        } else if self.fin.caststate == S_PLAY_ATK1 {
            stop = true;
        } else {
            self.fin.caststate = cur.next;
            self.fin.castframes += 1;
            let s = cast_sound(cur.next);
            if s != 0 {
                self.s_start(Org::Null, s);
            }
        }
        let info = self.mobjinfo[CAST[self.fin.castnum].1];
        let f = &mut self.fin;
        if !stop && f.castframes == 12 {
            f.castattacking = true;
            let pick = |melee| if melee { info.meleestate } else { info.missilestate };
            f.caststate = pick(f.castonmelee);
            f.castonmelee = !f.castonmelee;
            if f.caststate == S_NULL {
                f.caststate = pick(f.castonmelee);
            }
        }
        if stop || (f.castattacking && (f.castframes == 24 || f.caststate == info.seestate)) {
            f.castattacking = false;
            f.castframes = 0;
            f.caststate = info.seestate;
        }
        f.casttics = self.states[f.caststate].tics;
        if f.casttics == -1 {
            f.casttics = 15;
        }
    }

    /// F_CastResponder: any key kills the current cast member.
    pub fn f_responder(&mut self) -> bool {
        if self.fin.stage != 2 {
            return false;
        }
        if self.fin.castdeath {
            return true;
        }
        let info = self.mobjinfo[CAST[self.fin.castnum].1];
        let f = &mut self.fin;
        f.castdeath = true;
        f.caststate = info.deathstate;
        f.casttics = self.states[f.caststate].tics;
        f.castframes = 0;
        f.castattacking = false;
        if info.deathsound != 0 {
            self.s_start(Org::Null, info.deathsound);
        }
        true
    }

    pub fn f_drawer(&mut self) {
        match self.fin.stage {
            2 => self.f_cast_drawer(),
            0 => self.f_text_write(),
            _ => match self.gameepisode {
                1 => self.vid.patch(&self.wad, if self.ult() { "CREDIT" } else { "HELP2" }, 0, 0, 0),
                2 => self.vid.patch(&self.wad, "VICTORY2", 0, 0, 0),
                3 => self.f_bunny(),
                _ => self.vid.patch(&self.wad, "ENDPIC", 0, 0, 0),
            },
        }
    }

    fn f_text_write(&mut self) {
        self.vid.tile(&self.wad, self.fin.flat, 0, 200);
        let (mut cx, mut cy) = (10, 10);
        let n = ((self.fin.count - 10) / 3).max(0) as usize;
        for c in self.fin.text.bytes().take(n) {
            if c == b'\n' {
                cx = 10;
                cy += 11;
                continue;
            }
            let Some(d) = glyph(&self.wad, c) else {
                cx += 4;
                continue;
            };
            let w = Patch(d).width();
            if cx + w > 320 {
                break;
            }
            draw_patch(&mut self.vid.screens[0], d, cx, cy, false);
            cx += w;
        }
    }

    fn f_bunny(&mut self) {
        let count = self.fin.count;
        let scrolled = (320 - (count - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            if x + scrolled < 320 {
                self.vid.raw_column(&self.wad, "PFUB2", x + scrolled, x);
            } else {
                self.vid.raw_column(&self.wad, "PFUB1", x + scrolled - 320, x);
            }
        }
        if count < 1130 {
            return;
        }
        if count < 1180 {
            self.vid.patch(&self.wad, "END0", 0, 108, 68);
            self.fin.laststage = 0;
            return;
        }
        let stage = ((count - 1180) / 5).min(6);
        if stage > self.fin.laststage {
            self.s_start(Org::Null, sfx_pistol);
            self.fin.laststage = stage;
        }
        self.vid.patch(&self.wad, &format!("END{stage}"), 0, 108, 68);
    }

    fn f_cast_drawer(&mut self) {
        self.vid.patch(&self.wad, "BOSSBACK", 0, 0, 0);
        let name = self.s(CAST[self.fin.castnum].0);
        let mut cx = 160 - crate::video::string_width(&self.wad, &name) / 2;
        for c in name.bytes() {
            if let Some(d) = glyph(&self.wad, c) {
                draw_patch(&mut self.vid.screens[0], d, cx, 180, false);
                cx += Patch(d).width();
            } else {
                cx += 4;
            }
        }
        let st = &self.states[self.fin.caststate];
        if let Some(f) = self.gfx.sprites[st.sprite as usize].get((st.frame & 0x7fff) as usize) {
            let d = self.wad.data(self.gfx.firstspritelump + f.lump[0] as usize);
            draw_patch(&mut self.vid.screens[0], d, 160, 170, f.flip[0]);
        }
    }
}
