// Finale: text, end pictures, the cast (chapter 10 §6): state and per-tic logic.
use crate::defs::*;
use crate::game::*;
use crate::tables::*;

pub const F_TEXT: i32 = 0;
pub const F_ART: i32 = 1;
pub const F_CAST: i32 = 2;

pub const CASTORDER: [(usize, i32); 17] = [
    (T_CAST_ZOMBIEMAN, MT_ZOMBIEMAN),
    (T_CAST_SHOTGUN_GUY, MT_SHOTGUN_GUY),
    (T_CAST_CHAINGUNNER, MT_CHAINGUNNER),
    (T_CAST_IMP, MT_IMP),
    (T_CAST_DEMON, MT_DEMON),
    (T_CAST_LOST_SOUL, MT_LOST_SOUL),
    (T_CAST_CACODEMON, MT_CACODEMON),
    (T_CAST_HELL_KNIGHT, MT_HELL_KNIGHT),
    (T_CAST_BARON, MT_BARON),
    (T_CAST_ARACHNOTRON, MT_ARACHNOTRON),
    (T_CAST_PAIN_ELEMENTAL, MT_PAIN_ELEMENTAL),
    (T_CAST_REVENANT, MT_REVENANT),
    (T_CAST_MANCUBUS, MT_MANCUBUS),
    (T_CAST_ARCH_VILE, MT_ARCH_VILE),
    (T_CAST_SPIDER_MASTERMIND, MT_SPIDER_MASTERMIND),
    (T_CAST_CYBERDEMON, MT_CYBERDEMON),
    (T_CAST_PLAYER, MT_PLAYER),
];

pub struct FinState {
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
    pub laststage: i32, // last end-picture number that played a sound
}

impl FinState {
    pub fn new() -> FinState {
        FinState {
            stage: F_TEXT,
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

impl Game {
    pub fn start_finale(&mut self) {
        self.gameaction = GA_NOTHING;
        self.gamestate = GS_FINALE;
        self.viewactive = false;
        self.automapactive = false;
        let (t, f): (usize, &str) = if self.gamemode == COMMERCIAL {
            self.start_music(MUS_READ_M, true);
            let off = match self.gamemission {
                MISSION_PLUTONIA => T_FINALE_PLUTONIA_MAP06 - T_FINALE_MAP06,
                MISSION_TNT => T_FINALE_TNT_MAP06 - T_FINALE_MAP06,
                _ => 0,
            };
            match self.gamemap {
                6 => (T_FINALE_MAP06 + off, "BGFLAT06"),
                11 => (T_FINALE_MAP11 + off, "BGFLAT11"),
                20 => (T_FINALE_MAP20 + off, "BGFLAT20"),
                30 => (T_FINALE_MAP30 + off, "BGFLAT30"),
                15 => (T_FINALE_MAP15 + off, "BGFLAT15"),
                31 => (T_FINALE_MAP31 + off, "BGFLAT31"),
                _ => (T_FINALE_MAP06 + off, "BGFLAT06"),
            }
        } else {
            self.start_music(MUS_VICTOR, true);
            match self.gameepisode {
                1 => (T_FINALE_E1, "BGFLATE1"),
                2 => (T_FINALE_E2, "BGFLATE2"),
                3 => (T_FINALE_E3, "BGFLATE3"),
                4 => (T_FINALE_E4, "BGFLATE4"),
                _ => (T_FINALE_E1, "BGFLATE1"),
            }
        };
        self.fin.text = self.text(t);
        self.fin.flat = self.finale_bg(f);
        self.fin.stage = F_TEXT;
        self.fin.count = 0;
        self.fin.laststage = 0;
    }

    fn start_cast(&mut self) {
        self.r.force_wipe = true;
        self.fin.castnum = 0;
        self.fin.caststate = self.mobjinfo[CASTORDER[0].1 as usize].seestate;
        self.fin.casttics = self.states[self.fin.caststate as usize].tics;
        self.fin.castdeath = false;
        self.fin.stage = F_CAST;
        self.fin.castframes = 0;
        self.fin.castonmelee = 0;
        self.fin.castattacking = false;
        self.start_music(MUS_EVIL, true);
    }

    pub fn f_ticker(&mut self) {
        if self.gamemode == COMMERCIAL && self.fin.count > 50 {
            let mut any = false;
            for i in 0..MAXPLAYERS {
                if self.players[i].cmd.buttons != 0 {
                    any = true;
                    break;
                }
            }
            if any {
                if self.gamemap == 30 {
                    self.start_cast();
                } else {
                    self.gameaction = GA_WORLDDONE;
                }
            }
        }
        self.fin.count += 1;
        if self.fin.stage == F_CAST {
            self.cast_ticker();
        }
        if self.gamemode == COMMERCIAL {
            return;
        }
        if self.fin.stage == F_TEXT && self.fin.count as usize > self.fin.text.len() * 3 + 250 {
            self.fin.count = 0;
            self.fin.stage = F_ART;
            self.r.force_wipe = true;
            if self.gameepisode == 3 {
                self.start_music(MUS_BUNNY, false);
            }
        }
    }

    fn cast_seestate(&self) -> i32 {
        self.mobjinfo[CASTORDER[self.fin.castnum].1 as usize].seestate
    }

    fn cast_ticker(&mut self) {
        self.fin.casttics -= 1;
        if self.fin.casttics > 0 {
            return;
        }
        let cur = self.states[self.fin.caststate as usize];
        let mut stopattack = false;
        if cur.tics == -1 || cur.next == 0 {
            self.fin.castnum += 1;
            self.fin.castdeath = false;
            if self.fin.castnum >= CASTORDER.len() {
                self.fin.castnum = 0;
            }
            let info = self.mobjinfo[CASTORDER[self.fin.castnum].1 as usize];
            if info.seesound != 0 {
                self.start_sound_mobj(-1, info.seesound);
            }
            self.fin.caststate = info.seestate;
            self.fin.castframes = 0;
        } else {
            if self.fin.caststate == S_PLAYER_ATTACK_1 {
                stopattack = true;
            } else {
                let st = cur.next;
                self.fin.caststate = st;
                self.fin.castframes += 1;
                let snd = match st {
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
                if snd != 0 {
                    self.start_sound_mobj(-1, snd);
                }
            }
        }
        if !stopattack {
            if self.fin.castframes == 12 {
                self.fin.castattacking = true;
                let info = self.mobjinfo[CASTORDER[self.fin.castnum].1 as usize];
                if self.fin.castonmelee != 0 {
                    self.fin.caststate = info.meleestate;
                } else {
                    self.fin.caststate = info.missilestate;
                }
                self.fin.castonmelee ^= 1;
                if self.fin.caststate == 0 {
                    if self.fin.castonmelee != 0 {
                        self.fin.caststate = info.meleestate;
                    } else {
                        self.fin.caststate = info.missilestate;
                    }
                }
            }
            if self.fin.castattacking && (self.fin.castframes == 24 || self.fin.caststate == self.cast_seestate()) {
                stopattack = true;
            }
        }
        if stopattack {
            self.fin.castattacking = false;
            self.fin.castframes = 0;
            self.fin.caststate = self.cast_seestate();
        }
        self.fin.casttics = self.states[self.fin.caststate as usize].tics;
        if self.fin.casttics == -1 {
            self.fin.casttics = 15;
        }
    }

    // a key went down during the cast; returns true if used
    pub fn cast_key(&mut self) -> bool {
        if self.fin.stage != F_CAST {
            return false;
        }
        if self.fin.castdeath {
            return true;
        }
        let info = self.mobjinfo[CASTORDER[self.fin.castnum].1 as usize];
        self.fin.castdeath = true;
        self.fin.caststate = info.deathstate;
        self.fin.casttics = self.states[self.fin.caststate as usize].tics;
        self.fin.castframes = 0;
        self.fin.castattacking = false;
        if info.deathsound != 0 {
            self.start_sound_mobj(-1, info.deathsound);
        }
        true
    }
}

fn rd16(d: &[u8], p: usize) -> i32 {
    if p + 1 >= d.len() {
        return 0;
    }
    ((d[p] as u16) | ((d[p + 1] as u16) << 8)) as i16 as i32
}

impl Game {
    pub fn f_drawer(&mut self) {
        match self.fin.stage {
            F_CAST => self.f_cast_drawer(),
            F_TEXT => self.f_text_write(),
            _ => match self.gameepisode {
                1 => {
                    if self.gameversion >= EXE_ULTIMATE {
                        self.draw_patch_name(0, 0, "CREDIT");
                    } else {
                        self.draw_patch_name(0, 0, "HELP2");
                    }
                }
                2 => self.draw_patch_name(0, 0, "VICTORY2"),
                3 => self.f_bunny_scroll(),
                4 => self.draw_patch_name(0, 0, "ENDPIC"),
                _ => {}
            },
        }
    }

    fn f_text_write(&mut self) {
        let flat = self.fin.flat.clone();
        self.fill_flat(&flat, 0, 0, 320, 200);
        let mut count = (self.fin.count - 10) / 3;
        if count < 0 {
            count = 0;
        }
        let text: Vec<u8> = self.fin.text.bytes().collect();
        let mut cx = 10;
        let mut cy = 10;
        let mut i = 0;
        while count > 0 {
            count -= 1;
            if i >= text.len() {
                break;
            }
            let c = text[i];
            i += 1;
            if c == b'\n' {
                cx = 10;
                cy += 11;
                continue;
            }
            let c = c.to_ascii_uppercase() as i32 - 33;
            if c < 0 || c >= 63 {
                cx += 4;
                continue;
            }
            let l = self.ui.font[c as usize] as usize;
            let w = rd16(self.wad.lump(l), 0);
            if cx + w > 320 {
                break;
            }
            self.draw_patch(cx, cy, l, false);
            cx += w;
        }
    }

    fn f_cast_drawer(&mut self) {
        let bg = self.finale_bg("BGCASTCALL");
        self.draw_patch_name(0, 0, &bg);
        let name = self.text(CASTORDER[self.fin.castnum].0);
        let w = self.text_width(&name);
        let mut cx = 160 - w / 2;
        for c in name.bytes() {
            let c = c.to_ascii_uppercase() as i32 - 33;
            if c < 0 || c >= 63 {
                cx += 4;
                continue;
            }
            let l = self.ui.font[c as usize] as usize;
            let cw = rd16(self.wad.lump(l), 0);
            self.draw_patch(cx, 180, l, false);
            cx += cw;
        }
        let st = self.states[self.fin.caststate as usize];
        let sprite = st.sprite as usize;
        let frame = (st.frame & 0x7fff) as usize;
        if sprite < self.r.sprites.len() && frame < self.r.sprites[sprite].len() {
            let sf = self.r.sprites[sprite][frame];
            let lump = sf.lump[0] as usize;
            self.draw_patch(160, 170, lump, sf.flip[0]);
        }
    }

    fn f_bunny_scroll(&mut self) {
        let p1 = self.wad.get_num_for_name("PFUB2");
        let p2 = self.wad.get_num_for_name("PFUB1");
        let mut scrolled = 320 - (self.fin.count - 230) / 2;
        if scrolled > 320 {
            scrolled = 320;
        }
        if scrolled < 0 {
            scrolled = 0;
        }
        for x in 0..320 {
            if x + scrolled < 320 {
                self.f_draw_patch_col(x, p1, x + scrolled);
            } else {
                self.f_draw_patch_col(x, p2, x + scrolled - 320);
            }
        }
        if self.fin.count < 1130 {
            return;
        }
        if self.fin.count < 1180 {
            self.draw_patch_name((320 - 13 * 8) / 2, (200 - 8 * 8) / 2, "END0");
            self.fin.laststage = 0;
            return;
        }
        let mut stage = (self.fin.count - 1180) / 5;
        if stage > 6 {
            stage = 6;
        }
        if stage > self.fin.laststage {
            self.start_sound_mobj(-1, SFX_PISTOL);
            self.fin.laststage = stage;
        }
        let name = format!("END{}", stage);
        self.draw_patch_name((320 - 13 * 8) / 2, (200 - 8 * 8) / 2, &name);
    }

    fn f_draw_patch_col(&mut self, x: i32, lump: usize, col: i32) {
        let d = self.wad.lump(lump);
        let w = rd16(d, 0);
        if col < 0 || col >= w {
            return;
        }
        let p = 8 + 4 * col as usize;
        if p + 3 >= d.len() {
            return;
        }
        let mut off = (d[p] as u32 | (d[p + 1] as u32) << 8 | (d[p + 2] as u32) << 16 | (d[p + 3] as u32) << 24) as usize;
        loop {
            if off >= d.len() || d[off] == 0xff {
                break;
            }
            let td = d[off] as usize;
            let len = if off + 1 < d.len() { d[off + 1] as usize } else { 0 };
            for k in 0..len {
                let y = td + k;
                if y < 200 && off + 3 + k < d.len() {
                    self.r.screen[y * 320 + x as usize] = d[off + 3 + k];
                }
            }
            off += len + 4;
        }
    }
}
