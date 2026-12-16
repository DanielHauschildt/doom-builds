//! Chapter 10 §6: story texts, end pictures, cast. Drawing is in the render crate.
use crate::game::Event;
use crate::sound::Src;
use crate::tables::*;
use crate::*;

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Stage { #[default] Text, Picture, Cast }
#[derive(Default)]
pub struct Finale {
    pub stage: Stage,
    pub clock: i32,
    pub text: String,
    pub flat: String,
    /// last picture of "the end" that made its sound
    pub end_pic: i32,
    pub cast: usize,
    pub state: i32,
    tics: i32,
    steps: i32,
    attacking: bool,
    dying: bool,
    melee: bool,
}
pub const CAST: [(&str, i32); 17] = [
    ("cast zombieman", MT_ZOMBIEMAN), ("cast shotgun guy", MT_SHOTGUN_GUY), ("cast chaingunner", MT_CHAINGUNNER), ("cast imp", MT_IMP), ("cast demon", MT_DEMON),
    ("cast lost soul", MT_LOST_SOUL), ("cast cacodemon", MT_CACODEMON), ("cast hell knight", MT_HELL_KNIGHT), ("cast baron", MT_BARON),
    ("cast arachnotron", MT_ARACHNOTRON), ("cast pain elemental", MT_PAIN_ELEMENTAL), ("cast revenant", MT_REVENANT), ("cast mancubus", MT_MANCUBUS),
    ("cast arch-vile", MT_ARCH_VILE), ("cast spider mastermind", MT_SPIDER_MASTERMIND), ("cast cyberdemon", MT_CYBERDEMON), ("cast player", MT_PLAYER),
];
impl Game {
    pub fn start_finale(&mut self) {
        self.pending = Pending::None;
        self.phase = Phase::Finale;
        self.am.active = false;
        let (key, name, flat): (String, &str, &str) = if self.doom2() {
            let (name, flat) = match self.map {
                6 => ("BGFLAT06", "SLIME16"),
                11 => ("BGFLAT11", "RROCK14"),
                20 => ("BGFLAT20", "RROCK07"),
                30 => ("BGFLAT30", "RROCK17"),
                15 => ("BGFLAT15", "RROCK13"),
                _ => ("BGFLAT31", "RROCK19"),
            };
            let pack = match self.kind { Kind::Plutonia => "Plutonia ", Kind::Tnt => "TNT ", _ => "" };
            (format!("finale {pack}MAP{:02}", self.map), name, flat)
        } else {
            let e = self.episode.clamp(1, 4);
            (format!("finale E{e}"), ["BGFLATE1", "BGFLATE2", "BGFLATE3", "BGFLATE4"][e as usize - 1], ["FLOOR4_8", "SFLR6_1", "MFLR8_4", "MFLR8_3"][e as usize - 1])
        };
        self.fin = Finale { text: self.text(&key), flat: self.backgrounds.get(name).cloned().unwrap_or(flat.into()), ..Default::default() };
        self.music(if self.doom2() { MUS_READ_M } else { MUS_VICTOR }, true);
    }
    fn start_cast(&mut self) {
        self.wipe = true;
        self.fin.stage = Stage::Cast;
        self.fin.cast = 0;
        self.fin.steps = 0;
        self.fin.attacking = false;
        self.fin.dying = false;
        self.fin.melee = false;
        self.fin.state = self.info[CAST[0].1 as usize].see;
        self.fin.tics = self.states[self.fin.state as usize].tics;
        self.music(MUS_EVIL, true);
    }
    pub fn finale_tick(&mut self) {
        if self.doom2() && self.fin.clock > 50 && self.players.iter().any(|p| p.cmd.buttons != 0) {
            if self.map == 30 {
                self.start_cast();
            } else {
                self.pending = Pending::WorldDone;
            }
        }
        self.fin.clock += 1;
        if self.fin.stage == Stage::Cast {
            return self.cast_tick();
        }
        if !self.doom2() && self.fin.stage == Stage::Text && self.fin.clock > 3 * self.fin.text.chars().count() as i32 + 250 {
            self.fin.clock = 0;
            self.fin.stage = Stage::Picture;
            self.wipe = true;
            if self.episode == 3 {
                self.music(MUS_BUNNY, false);
            }
        }
    }
    fn cast_tick(&mut self) {
        self.fin.tics -= 1;
        if self.fin.tics > 0 {
            return;
        }
        let st = self.states[self.fin.state as usize];
        let mut stop_attack = false;
        if st.tics == -1 || st.next == 0 {
            self.fin.cast = (self.fin.cast + 1) % CAST.len();
            self.fin.dying = false;
            let inf = self.info[CAST[self.fin.cast].1 as usize];
            if inf.seesound != 0 {
                self.sound(Src::None, inf.seesound);
            }
            self.fin.state = inf.see;
            self.fin.steps = 0;
        } else if self.fin.state == 154 {
            stop_attack = true;
        } else {
            self.fin.state = st.next;
            self.fin.steps += 1;
            let s = match st.next {
                154 => SFX_DSHTGN,
                185 => SFX_PISTOL,
                218 | 417..=419 | 616 | 617 => SFX_SHOTGN,
                256 => SFX_VILATK,
                336 => SFX_SKESWG,
                338 => SFX_SKEPCH,
                340 => SFX_SKEATK,
                377 | 380 | 383 | 505 | 538 | 567 => SFX_FIRSHT,
                454 => SFX_CLAW,
                486 => SFX_SGTATK,
                590 | 710 => SFX_SKLATK,
                648 => SFX_PLASMA,
                685 | 687 | 689 => SFX_RLAUNC,
                _ => 0,
            };
            if s != 0 {
                self.sound(Src::None, s);
            }
        }
        let inf = self.info[CAST[self.fin.cast].1 as usize];
        let f = &mut self.fin;
        if !stop_attack {
            if f.steps == 12 {
                f.attacking = true;
                f.state = if f.melee { inf.melee } else { inf.missile };
                f.melee = !f.melee;
                if f.state == 0 {
                    f.state = if f.melee { inf.melee } else { inf.missile };
                }
            }
            stop_attack = f.attacking && (f.steps == 24 || f.state == inf.see);
        }
        if stop_attack {
            f.attacking = false;
            f.steps = 0;
            f.state = inf.see;
        }
        f.tics = self.states[f.state as usize].tics;
        if f.tics == -1 {
            f.tics = 15;
        }
    }
    pub fn finale_responder(&mut self, ev: &Event) -> bool {
        if self.fin.stage != Stage::Cast || !matches!(ev, Event::Down(_)) {
            return false;
        }
        if !self.fin.dying {
            let inf = self.info[CAST[self.fin.cast].1 as usize];
            self.fin.dying = true;
            self.fin.state = inf.death;
            self.fin.tics = self.states[inf.death as usize].tics;
            self.fin.steps = 0;
            self.fin.attacking = false;
            if inf.deathsound != 0 {
                self.sound(Src::None, inf.deathsound);
            }
        }
        true
    }
}
