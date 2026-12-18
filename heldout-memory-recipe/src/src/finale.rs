// f_finale.c: end-of-episode text, art screens, bunny scroll, cast call
use crate::defs::*;
use crate::game::Game;
use crate::info::*;

const TEXTSPEED: i32 = 3;
const TEXTWAIT: i32 = 250;

pub static CASTORDER: [(&str, usize); 17] = [
    ("CC_ZOMBIE", MT_POSSESSED), ("CC_SHOTGUN", MT_SHOTGUY), ("CC_HEAVY", MT_CHAINGUY), ("CC_IMP", MT_TROOP),
    ("CC_DEMON", MT_SERGEANT), ("CC_LOST", MT_SKULL), ("CC_CACO", MT_HEAD), ("CC_HELL", MT_KNIGHT),
    ("CC_BARON", MT_BRUISER), ("CC_ARACH", MT_BABY), ("CC_PAIN", MT_PAIN), ("CC_REVEN", MT_UNDEAD),
    ("CC_MANCU", MT_FATSO), ("CC_ARCH", MT_VILE), ("CC_SPIDER", MT_SPIDER), ("CC_CYBER", MT_CYBORG),
    ("CC_HERO", MT_PLAYER),
];

#[derive(Default)]
pub struct Finale {
    pub stage: i32,
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub castnum: usize,
    pub casttics: i32,
    pub caststate: usize,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: i32,
    pub castattacking: bool,
    pub laststage: i32,
}

impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        let (t, f) = if self.commercial() {
            self.s_start_music("read_m");
            match self.gamemap {
                6 => ("C1TEXT", "BGFLAT06"),
                11 => ("C2TEXT", "BGFLAT11"),
                20 => ("C3TEXT", "BGFLAT20"),
                30 => ("C4TEXT", "BGFLAT30"),
                15 => ("C5TEXT", "BGFLAT15"),
                31 => ("C6TEXT", "BGFLAT31"),
                _ => ("C1TEXT", "BGFLAT06"),
            }
        } else {
            self.s_start_music("victor");
            match self.gameepisode {
                1 => ("E1TEXT", "BGFLATE1"),
                2 => ("E2TEXT", "BGFLATE2"),
                3 => ("E3TEXT", "BGFLATE3"),
                4 => ("E4TEXT", "BGFLATE4"),
                _ => ("E1TEXT", "BGFLATE1"),
            }
        };
        self.fi.text = self.s(t);
        self.fi.flat = self.s(f);
        self.fi.stage = 0;
        self.fi.count = 0;
    }

    pub fn f_ticker(&mut self) {
        if self.commercial() && self.fi.count > 50 {
            let any = (0..MAXPLAYERS).any(|i| self.players[i].cmd.buttons != 0);
            if any {
                if self.gamemap == 30 {
                    self.f_start_cast();
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        self.fi.count += 1;
        if self.fi.stage == 2 {
            self.f_cast_ticker();
            return;
        }
        if self.commercial() { return; }
        if self.fi.stage == 0 && self.fi.count > self.fi.text.len() as i32 * TEXTSPEED + TEXTWAIT {
            self.fi.count = 0;
            self.fi.stage = 1;
            self.r.wipegamestate = None;
            if self.gameepisode == 3 { self.s_start_music("bunny"); }
        }
    }

    fn f_start_cast(&mut self) {
        self.r.wipegamestate = None;
        self.fi.castnum = 0;
        self.fi.caststate = self.mobjinfo[CASTORDER[0].1].seestate;
        self.fi.casttics = self.states[self.fi.caststate].tics;
        self.fi.castdeath = false;
        self.fi.stage = 2;
        self.fi.castframes = 0;
        self.fi.castonmelee = 0;
        self.fi.castattacking = false;
        self.s_start_music("evil");
    }

    fn f_cast_ticker(&mut self) {
        self.fi.casttics -= 1;
        if self.fi.casttics > 0 { return; }
        let mut stopattack = false;
        let cs = self.states[self.fi.caststate];
        if cs.tics == -1 || cs.nextstate == S_NULL {
            self.fi.castnum += 1;
            self.fi.castdeath = false;
            if self.fi.castnum >= CASTORDER.len() { self.fi.castnum = 0; }
            let ty = CASTORDER[self.fi.castnum].1;
            if self.mobjinfo[ty].seesound != 0 {
                let s = self.mobjinfo[ty].seesound;
                self.s_start_sound(None, s);
            }
            self.fi.caststate = self.mobjinfo[ty].seestate;
            self.fi.castframes = 0;
        } else if self.fi.caststate == S_PLAY_ATK1 {
            stopattack = true;
        } else {
            let st = cs.nextstate;
            self.fi.caststate = st;
            self.fi.castframes += 1;
            let sfx = match st {
                S_PLAY_ATK1 => SFX_DSHTGN,
                S_POSS_ATK2 => SFX_PISTOL,
                S_SPOS_ATK2 => SFX_SHOTGN,
                S_VILE_ATK2 => SFX_VILATK,
                S_SKEL_FIST2 => SFX_SKESWG,
                S_SKEL_FIST4 => SFX_SKEPCH,
                S_SKEL_MISS2 => SFX_SKEATK,
                S_FATT_ATK8 | S_FATT_ATK5 | S_FATT_ATK2 => SFX_FIRSHT,
                S_CPOS_ATK2 | S_CPOS_ATK3 | S_CPOS_ATK4 => SFX_SHOTGN,
                S_TROO_ATK3 => SFX_CLAW,
                S_SARG_ATK2 => SFX_SGTATK,
                S_BOSS_ATK2 | S_BOS2_ATK2 | S_HEAD_ATK2 => SFX_FIRSHT,
                S_SKULL_ATK2 => SFX_SKLATK,
                S_SPID_ATK2 | S_SPID_ATK3 => SFX_SHOTGN,
                S_BSPI_ATK2 => SFX_PLASMA,
                S_CYBER_ATK2 | S_CYBER_ATK4 | S_CYBER_ATK6 => SFX_RLAUNC,
                S_PAIN_ATK3 => SFX_SKLATK,
                _ => 0,
            };
            if sfx != 0 { self.s_start_sound(None, sfx); }
        }
        let ty = CASTORDER[self.fi.castnum].1;
        if !stopattack {
            if self.fi.castframes == 12 {
                self.fi.castattacking = true;
                self.fi.caststate = if self.fi.castonmelee != 0 { self.mobjinfo[ty].meleestate } else { self.mobjinfo[ty].missilestate };
                self.fi.castonmelee ^= 1;
                if self.fi.caststate == S_NULL {
                    self.fi.caststate = if self.fi.castonmelee != 0 { self.mobjinfo[ty].meleestate } else { self.mobjinfo[ty].missilestate };
                }
            }
        }
        if stopattack || (self.fi.castattacking && (self.fi.castframes == 24 || self.fi.caststate == self.mobjinfo[ty].seestate)) {
            self.fi.castattacking = false;
            self.fi.castframes = 0;
            self.fi.caststate = self.mobjinfo[ty].seestate;
        }
        self.fi.casttics = self.states[self.fi.caststate].tics;
        if self.fi.casttics == -1 { self.fi.casttics = 15; }
    }

    /// F_CastResponder: a key press kills the current cast member
    pub fn f_cast_responder(&mut self) -> bool {
        if self.fi.stage != 2 { return false; }
        if self.fi.castdeath { return true; }
        self.fi.castdeath = true;
        let ty = CASTORDER[self.fi.castnum].1;
        self.fi.caststate = self.mobjinfo[ty].deathstate;
        self.fi.casttics = self.states[self.fi.caststate].tics;
        self.fi.castframes = 0;
        self.fi.castattacking = false;
        let ds = self.mobjinfo[ty].deathsound;
        if ds != 0 { self.s_start_sound(None, ds); }
        true
    }

    // ---------------- drawing ----------------

    pub fn fill_flat(&mut self, flatname: &str) {
        let Some(l) = self.wad.check_num(flatname) else { return };
        let flat = self.wad.lump(l).to_vec();
        if flat.len() < 4096 { return; }
        for y in 0..SCREENHEIGHT {
            for x in 0..SCREENWIDTH {
                self.video.screen[y * SCREENWIDTH + x] = flat[((y & 63) << 6) + (x & 63)];
            }
        }
    }

    fn f_text_write(&mut self) {
        let flat = self.fi.flat.clone();
        self.fill_flat(&flat);
        let mut cx = 10;
        let mut cy = 10;
        let mut count = (self.fi.count - 10) / TEXTSPEED;
        if count < 0 { count = 0; }
        let text = self.fi.text.clone();
        for ch in text.chars() {
            if count == 0 { break; }
            count -= 1;
            if ch == '\n' {
                cx = 10;
                cy += 11;
                continue;
            }
            let c = ch.to_ascii_uppercase() as i32 - '!' as i32;
            if c < 0 || c > 63 {
                cx += 4;
                continue;
            }
            let name = format!("STCFN{:03}", c + 33);
            let w = self.patch_size(&name).0;
            if cx + w > SCREENWIDTH as i32 { break; }
            self.v_draw_patch(cx, cy, &name);
            cx += w;
        }
    }

    fn f_bunny_scroll(&mut self) {
        let mut scrolled = 320 - (self.fi.count - 230) / 2;
        scrolled = scrolled.clamp(0, 320);
        let p1 = self.wad.try_lump("PFUB2").map(|v| v.to_vec());
        let p2 = self.wad.try_lump("PFUB1").map(|v| v.to_vec());
        if let (Some(p1), Some(p2)) = (p1, p2) {
            for x in 0..SCREENWIDTH as i32 {
                let (p, col) = if x + scrolled < 320 { (&p1, x + scrolled) } else { (&p2, x + scrolled - 320) };
                if col >= crate::rdata::patch_width(p) { continue; }
                let scr = &mut self.video.screen;
                crate::rdata::for_each_post(p, col, |top, px| {
                    for (k, &c) in px.iter().enumerate() {
                        let y = top + k as i32;
                        if (0..SCREENHEIGHT as i32).contains(&y) { scr[y as usize * SCREENWIDTH + x as usize] = c; }
                    }
                });
            }
        }
        if self.fi.count < 1130 { return; }
        if self.fi.count < 1180 {
            self.v_draw_patch((320 - 13 * 8) / 2, (200 - 8 * 8) / 2, "END0");
            self.fi.laststage = 0;
            return;
        }
        let stage = ((self.fi.count - 1180) / 5).min(6);
        if stage > self.fi.laststage {
            self.s_start_sound(None, SFX_PISTOL);
            self.fi.laststage = stage;
        }
        self.v_draw_patch((320 - 13 * 8) / 2, (200 - 8 * 8) / 2, &format!("END{}", stage));
    }

    fn f_cast_drawer(&mut self) {
        self.v_draw_patch(0, 0, "BOSSBACK");
        let name = self.s(CASTORDER[self.fi.castnum].0);
        let w = self.string_width(&name);
        self.write_text(160 - w / 2, 180, &name);
        let st = self.states[self.fi.caststate];
        let sd = &self.rd.sprites[st.sprite];
        let fr = (st.frame & FF_FRAMEMASK) as usize;
        if fr < sd.frames.len() {
            let f = &sd.frames[fr];
            let lump = f.lump[0] as usize;
            let flip = f.flip[0];
            let l = self.rd.firstspritelump + lump;
            let p = self.wad.lump(l).to_vec();
            crate::video::draw_patch_raw(&mut self.video.screen, 160, 170, &p, flip);
        }
    }

    pub fn f_drawer(&mut self) {
        if self.fi.stage == 2 {
            self.f_cast_drawer();
            return;
        }
        if self.fi.stage == 0 {
            self.f_text_write();
            return;
        }
        match self.gameepisode {
            1 => {
                let n = if self.gamemode == GameMode::Retail { "CREDIT" } else { "HELP2" };
                self.v_draw_patch(0, 0, n);
            }
            2 => self.v_draw_patch(0, 0, "VICTORY2"),
            3 => self.f_bunny_scroll(),
            _ => self.v_draw_patch(0, 0, "ENDPIC"),
        }
    }
}
