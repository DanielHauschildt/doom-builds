// Cast of Doom II (chapter 10 §6.3) and the animations of the intermission (§5.7).
use crate::defs::*;
use crate::flow::WiState;
use crate::game::Game;
use crate::tables::{mt, sfx};

pub const CAST_ORDER: [(&str, usize); 17] = [
    ("cast zombieman", mt::ZOMBIEMAN),
    ("cast shotgun guy", mt::SHOTGUN_GUY),
    ("cast chaingunner", mt::CHAINGUNNER),
    ("cast imp", mt::IMP),
    ("cast demon", mt::DEMON),
    ("cast lost soul", mt::LOST_SOUL),
    ("cast cacodemon", mt::CACODEMON),
    ("cast hell knight", mt::HELL_KNIGHT),
    ("cast baron", mt::BARON),
    ("cast arachnotron", mt::ARACHNOTRON),
    ("cast pain elemental", mt::PAIN_ELEMENTAL),
    ("cast revenant", mt::REVENANT),
    ("cast mancubus", mt::MANCUBUS),
    ("cast arch-vile", mt::ARCH_VILE),
    ("cast spider mastermind", mt::SPIDER_MASTERMIND),
    ("cast cyberdemon", mt::CYBERDEMON),
    ("cast player", mt::PLAYER),
];

#[derive(Clone, Debug, Default)]
pub struct Cast {
    pub num: usize,
    pub state: usize,
    pub tics: i32,
    pub death: bool,
    pub frames: i32,
    pub onmelee: bool,
    pub attacking: bool,
}

/// (type ALWAYS=0 / LEVEL=1, period, pictures, x, y, level)
pub struct WiAnim {
    pub kind: u8,
    pub period: i32,
    pub nanims: i32,
    pub x: i32,
    pub y: i32,
    pub level: i32,
}

const fn a(kind: u8, period: i32, nanims: i32, x: i32, y: i32, level: i32) -> WiAnim {
    WiAnim { kind, period, nanims, x, y, level }
}

pub static WI_ANIMS: [&[WiAnim]; 3] = [
    &[
        a(0, 11, 3, 224, 104, 0),
        a(0, 11, 3, 184, 160, 0),
        a(0, 11, 3, 112, 136, 0),
        a(0, 11, 3, 72, 112, 0),
        a(0, 11, 3, 88, 96, 0),
        a(0, 11, 3, 64, 48, 0),
        a(0, 11, 3, 192, 40, 0),
        a(0, 11, 3, 136, 16, 0),
        a(0, 11, 3, 80, 16, 0),
        a(0, 11, 3, 64, 24, 0),
    ],
    &[
        a(1, 11, 1, 128, 136, 1),
        a(1, 11, 1, 128, 136, 2),
        a(1, 11, 1, 128, 136, 3),
        a(1, 11, 1, 128, 136, 4),
        a(1, 11, 1, 128, 136, 5),
        a(1, 11, 1, 128, 136, 6),
        a(1, 11, 1, 128, 136, 7),
        a(1, 11, 3, 192, 144, 8),
        a(1, 11, 1, 128, 136, 8),
    ],
    &[
        a(0, 11, 3, 104, 168, 0),
        a(0, 11, 3, 40, 136, 0),
        a(0, 11, 3, 160, 96, 0),
        a(0, 11, 3, 104, 80, 0),
        a(0, 11, 3, 120, 32, 0),
        a(0, 8, 3, 40, 0, 0),
    ],
];

impl Game {
    pub fn wi_init_anims(&mut self) {
        if self.commercial || self.wminfo.epsd > 2 || self.wminfo.epsd < 0 {
            return;
        }
        let list = WI_ANIMS[self.wminfo.epsd as usize];
        let bcnt = self.inter.bcnt;
        let mut v = Vec::with_capacity(list.len());
        for an in list.iter() {
            let next = if an.kind == 0 { bcnt + 1 + self.m_random_inter() % an.period } else { bcnt + 1 };
            v.push((next, -1));
        }
        self.inter.anims = v;
    }

    pub fn wi_update_anims(&mut self) {
        if self.commercial || self.wminfo.epsd > 2 || self.wminfo.epsd < 0 {
            return;
        }
        let list = WI_ANIMS[self.wminfo.epsd as usize];
        let bcnt = self.inter.bcnt;
        for (i, an) in list.iter().enumerate() {
            if i >= self.inter.anims.len() {
                break;
            }
            let (next, ctr) = self.inter.anims[i];
            if bcnt != next {
                continue;
            }
            if an.kind == 0 {
                let mut c = ctr + 1;
                if c >= an.nanims {
                    c = 0;
                }
                self.inter.anims[i] = (bcnt + an.period, c);
            } else if !(self.inter.state == WiState::StatCount && i == 7) && self.wminfo.next == an.level {
                let mut c = ctr + 1;
                if c == an.nanims {
                    c -= 1;
                }
                self.inter.anims[i] = (bcnt + an.period, c);
            }
        }
    }

    pub fn start_cast(&mut self) {
        self.wipe_requested = true;
        let c = &mut self.finale.cast;
        c.num = 0;
        c.state = self.mobjinfo[CAST_ORDER[0].1].seestate;
        c.tics = self.states[c.state].tics;
        c.death = false;
        c.frames = 0;
        c.onmelee = false;
        c.attacking = false;
        self.finale.stage = 2;
    }

    pub fn cast_ticker(&mut self) {
        let mut c = self.finale.cast.clone();
        c.tics -= 1;
        if c.tics > 0 {
            self.finale.cast = c;
            return;
        }
        let st = self.states[c.state];
        let mut stop_attack = false;
        if st.tics == -1 || st.next == 0 {
            c.num += 1;
            c.death = false;
            if c.num >= CAST_ORDER.len() {
                c.num = 0;
            }
            let info = self.mobjinfo[CAST_ORDER[c.num].1];
            if info.seesound != 0 {
                self.start_sound(SoundOrigin::None, info.seesound);
            }
            c.state = info.seestate;
            c.frames = 0;
        } else if c.state == crate::tables::st::PLAYER_ATTACK_1 {
            stop_attack = true;
        } else {
            let ns = st.next as usize;
            c.state = ns;
            c.frames += 1;
            let s = match ns {
                154 => sfx::DSHTGN,
                185 => sfx::PISTOL,
                218 => sfx::SHOTGN,
                256 => sfx::VILATK,
                336 => sfx::SKESWG,
                338 => sfx::SKEPCH,
                340 => sfx::SKEATK,
                377 | 380 | 383 => sfx::FIRSHT,
                417 | 418 | 419 => sfx::SHOTGN,
                454 => sfx::CLAW,
                486 => sfx::SGTATK,
                505 | 538 | 567 => sfx::FIRSHT,
                590 => sfx::SKLATK,
                616 | 617 => sfx::SHOTGN,
                648 => sfx::PLASMA,
                685 | 687 | 689 => sfx::RLAUNC,
                710 => sfx::SKLATK,
                _ => 0,
            };
            if s != 0 {
                self.start_sound(SoundOrigin::None, s);
            }
        }
        let info = self.mobjinfo[CAST_ORDER[c.num].1];
        if !stop_attack && c.frames == 12 {
            c.attacking = true;
            c.state = if c.onmelee { info.meleestate } else { info.missilestate };
            c.onmelee = !c.onmelee;
            if c.state == 0 {
                c.state = if c.onmelee { info.meleestate } else { info.missilestate };
            }
        }
        if stop_attack || (c.attacking && (c.frames == 24 || c.state == info.seestate)) {
            c.attacking = false;
            c.frames = 0;
            c.state = info.seestate;
        }
        c.tics = self.states[c.state].tics;
        if c.tics == -1 {
            c.tics = 15;
        }
        self.finale.cast = c;
    }
}
