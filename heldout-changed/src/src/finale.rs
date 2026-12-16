//! Finale: text, end pictures, cast (chapter 10 §6)
use crate::game::*;
use crate::video::patch;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fs {
    Text,
    Picture,
    Cast,
}
pub struct Finale {
    pub stage: Fs,
    clock: i32,
    text: String,
    flat: String,
    laststage: i32,
    // cast
    num: usize,
    state: i32,
    tics: i32,
    steps: i32,
    dying: bool,
    attacking: bool,
    melee: bool,
}
impl Finale {
    pub fn new() -> Finale {
        Finale {
            stage: Fs::Text,
            clock: 0,
            text: String::new(),
            flat: String::new(),
            laststage: 0,
            num: 0,
            state: 0,
            tics: 0,
            steps: 0,
            dying: false,
            attacking: false,
            melee: false,
        }
    }
}
const CAST: [(&str, usize); 17] = [
    ("zombieman", 1),
    ("shotgun guy", 2),
    ("chaingunner", 10),
    ("imp", 11),
    ("demon", 12),
    ("lost soul", 18),
    ("cacodemon", 14),
    ("hell knight", 17),
    ("baron", 15),
    ("arachnotron", 20),
    ("pain elemental", 22),
    ("revenant", 5),
    ("mancubus", 8),
    ("arch-vile", 3),
    ("spider mastermind", 19),
    ("cyberdemon", 21),
    ("player", 0),
];
fn cast_sound(s: i32) -> Option<&'static str> {
    Some(match s {
        154 => "dshtgn",
        185 => "pistol",
        218 => "shotgn",
        256 => "vilatk",
        336 => "skeswg",
        338 => "skepch",
        340 => "skeatk",
        377 | 380 | 383 => "firsht",
        417..=419 => "shotgn",
        454 => "claw",
        486 => "sgtatk",
        505 | 538 | 567 => "firsht",
        590 => "sklatk",
        616 | 617 => "shotgn",
        648 => "plasma",
        685 | 687 | 689 => "rlaunc",
        710 => "sklatk",
        _ => return None,
    })
}
impl Game {
    pub fn start_finale(&mut self) {
        self.action = Action::Nothing;
        self.phase = Phase::Finale;
        self.viewactive = false;
        self.am.active = false;
        let d2 = self.doom2();
        self.change_music(if d2 { "read_m" } else { "victor" }, true);
        let (key, flat, name) = if d2 {
            let flat = match self.map {
                6 => "SLIME16",
                11 => "RROCK14",
                20 => "RROCK07",
                30 => "RROCK17",
                15 => "RROCK13",
                _ => "RROCK19",
            };
            let g = match self.mission {
                Mission::Tnt => "TNT ",
                Mission::Plut => "Plutonia ",
                _ => "",
            };
            (format!("finale {g}MAP{:02}", self.map), flat, format!("BGFLAT{:02}", self.map))
        } else {
            let flat = match self.episode {
                1 => "FLOOR4_8",
                2 => "SFLR6_1",
                3 => "MFLR8_4",
                _ => "MFLR8_3",
            };
            (format!("finale E{}", self.episode.clamp(1, 4)), flat, format!("BGFLATE{}", self.episode))
        };
        self.fin.text = self.d.texts.get(&key).map(|t| t.0.clone()).unwrap_or_default();
        self.fin.flat = self.d.backs.get(&name).cloned().unwrap_or(flat.into());
        self.fin.stage = Fs::Text;
        self.fin.clock = 0;
    }
    pub fn f_ticker(&mut self) {
        let d2 = self.doom2();
        if d2 && self.fin.clock > 50 && self.players.iter().any(|p| p.cmd.buttons != 0) {
            if self.map == 30 {
                self.start_cast();
            } else {
                self.action = Action::WorldDone;
            }
        }
        self.fin.clock += 1;
        if self.fin.stage == Fs::Cast {
            self.cast_tick();
            return;
        }
        if !d2 && self.fin.stage == Fs::Text && self.fin.clock > self.fin.text.len() as i32 * 3 + 250 {
            self.fin.clock = 0;
            self.fin.stage = Fs::Picture;
            self.wipe_level = true;
            if self.episode == 3 {
                self.change_music("bunny", false);
            }
        }
    }
    fn start_cast(&mut self) {
        self.wipe_level = true;
        let s = self.d.things[CAST[0].1].seestate;
        self.fin.num = 0;
        self.fin.state = s;
        self.fin.tics = self.d.states[s as usize].tics;
        self.fin.dying = false;
        self.fin.stage = Fs::Cast;
        self.fin.steps = 0;
        self.fin.melee = false;
        self.fin.attacking = false;
        self.change_music("evil", true);
    }
    fn cast_tick(&mut self) {
        self.fin.tics -= 1;
        if self.fin.tics > 0 {
            return;
        }
        let st = self.d.states[self.fin.state as usize].clone();
        let mut stop = false;
        if st.tics == -1 || st.next == 0 {
            self.fin.num = (self.fin.num + 1) % CAST.len();
            self.fin.dying = false;
            let t = self.d.things[CAST[self.fin.num].1].clone();
            if t.seesound != 0 {
                self.start_sound(Org::Nowhere, t.seesound);
            }
            self.fin.state = t.seestate;
            self.fin.steps = 0;
        } else if self.fin.state == 154 {
            stop = true;
        } else {
            self.fin.state = st.next;
            self.fin.steps += 1;
            if let Some(s) = cast_sound(st.next) {
                self.sound(Org::Nowhere, s);
            }
        }
        let t = self.d.things[CAST[self.fin.num].1].clone();
        if !stop {
            if self.fin.steps == 12 {
                self.fin.attacking = true;
                let (a, b) = if self.fin.melee { (t.meleestate, t.missilestate) } else { (t.missilestate, t.meleestate) };
                self.fin.melee = !self.fin.melee;
                self.fin.state = if a != 0 { a } else { b };
            }
            if self.fin.attacking && (self.fin.steps == 24 || self.fin.state == t.seestate) {
                stop = true;
            }
        }
        if stop {
            self.fin.attacking = false;
            self.fin.steps = 0;
            self.fin.state = t.seestate;
        }
        let n = self.d.states[self.fin.state as usize].tics;
        self.fin.tics = if n == -1 { 15 } else { n };
    }
    /// true: the key is used up
    pub fn f_key(&mut self, down: bool) -> bool {
        if self.fin.stage != Fs::Cast || !down {
            return false;
        }
        if !self.fin.dying {
            let t = self.d.things[CAST[self.fin.num].1].clone();
            self.fin.dying = true;
            self.fin.state = t.deathstate;
            self.fin.tics = self.d.states[t.deathstate as usize].tics;
            self.fin.steps = 0;
            self.fin.attacking = false;
            if t.deathsound != 0 {
                self.start_sound(Org::Nowhere, t.deathsound);
            }
        }
        true
    }
    pub fn f_draw(&mut self) {
        match self.fin.stage {
            Fs::Text => {
                let f = self.wad.get(&self.fin.flat);
                for y in 0..200 {
                    for x in 0..320 {
                        self.v.scr[y * 320 + x] = f.get((y & 63) * 64 + (x & 63)).copied().unwrap_or(0);
                    }
                }
                let n = ((self.fin.clock - 10) / 3).max(0) as usize;
                let t = self.fin.text.clone();
                self.write_text(&t.as_bytes()[..n.min(t.len())], 10, 10, 11);
            }
            Fs::Picture => match self.episode {
                1 => self.draw(if self.ultimate { "CREDIT" } else { "HELP2" }, 0, 0),
                2 => self.draw("VICTORY2", 0, 0),
                3 => self.bunny(),
                4 => self.draw("ENDPIC", 0, 0),
                _ => {}
            },
            Fs::Cast => {
                let b = self.d.backs.get("BGCASTCALL").cloned().unwrap_or("BOSSBACK".into());
                self.draw(&b, 0, 0);
                let t = self.d.text(&format!("cast {}", CAST[self.fin.num].0));
                let w = self.text_width(&t);
                self.write_text(t.as_bytes(), 160 - w / 2, 180, 11);
                let st = &self.d.states[self.fin.state as usize];
                let (l, flip) = self.r.sprite(st.sprite, st.frame & 0x7fff, 0);
                let p = self.wad.data(l);
                patch(&mut self.v.scr, p, 160, 170, flip);
            }
        }
    }
    fn bunny(&mut self) {
        let col = (320 - (self.fin.clock - 230) / 2).clamp(0, 320);
        for (i, n) in ["PFUB2", "PFUB1"].iter().enumerate() {
            let mut tmp = vec![0u8; 64000];
            let mut p = self.wad.get(n).to_vec();
            p[4..8].fill(0);
            patch(&mut tmp, &p, 0, 0, false);
            for x in 0..320 {
                let s = x + col - 320 * i as i32;
                if (0..320).contains(&s) {
                    for y in 0..200 {
                        self.v.scr[y * 320 + x as usize] = tmp[y * 320 + s as usize];
                    }
                }
            }
        }
        if self.fin.clock < 1130 {
            return;
        }
        if self.fin.clock < 1180 {
            self.draw("END0", 108, 68);
            self.fin.laststage = 0;
            return;
        }
        let n = ((self.fin.clock - 1180) / 5).min(6);
        if n > self.fin.laststage {
            self.sound(Org::Nowhere, "pistol");
            self.fin.laststage = n;
        }
        self.draw(&format!("END{n}"), 108, 68);
    }
}
