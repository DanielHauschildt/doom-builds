//! Chapter 01: tics, games, levels, completion, results page, finale, title loop.
use super::level::*;
use super::mobj::ONFLOORZ;
use super::*;

#[derive(Clone, Debug, Default)]
pub struct WbPlayer {
    pub in_game: bool,
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    pub time: i32,
    pub frags: [i32; 4],
}

#[derive(Clone, Debug, Default)]
pub struct WbStartStruct {
    pub epsd: i32,
    pub last: i32,
    pub next: i32,
    pub didsecret: bool,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
    pub qualified: bool,
    pub retry: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FinaleStage {
    #[default]
    Text,
    ArtScreen,
    Cast,
}

#[derive(Clone, Debug, Default)]
pub struct FlowState {
    pub player_spawned: [bool; 4],
    pub onground: bool,
    pub start_health: i32,
    pub start_bullets: i32,
    // title loop
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    // results page
    pub wi_clock: i32,
    pub wi_hurry: bool,
    pub wi_attackdown: [bool; 4],
    pub wi_usedown: [bool; 4],
    // finale
    pub finale_stage: FinaleStage,
    pub finale_count: i32,
    pub finale_text: String,
    pub finale_flat: String,
    pub cast_num: usize,
    pub cast_tics: i32,
    pub cast_state: usize,
    pub cast_deathstate: bool,
    pub cast_frames: i32,
    pub cast_onmelee: bool,
    pub cast_attacking: bool,
    pub cast_keys: i32,
    // screen
    pub melt_request: bool,
    pub automap_close: bool,
    pub screenshot_request: bool,
    pub next_map_memory: i32,
    pub quit: bool,
    pub turbo_msg: Vec<String>,
}

pub const CAST_ORDER: [(&str, usize); 17] = [
    ("cast zombieman", mt::ZOMBIEMAN),
    ("cast shotgun guy", mt::SHOTGUN_GUY),
    ("cast chaingunner", 10),
    ("cast imp", mt::IMP),
    ("cast demon", mt::DEMON),
    ("cast lost soul", mt::LOST_SOUL),
    ("cast cacodemon", 14),
    ("cast hell knight", 17),
    ("cast baron", mt::BARON),
    ("cast arachnotron", 21),
    ("cast pain elemental", 22),
    ("cast revenant", 5),
    ("cast mancubus", 8),
    ("cast arch-vile", 3),
    ("cast spider mastermind", 20),
    ("cast cyberdemon", 19),
    ("cast player", mt::PLAYER),
];

const PARS1: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const PARS2: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150,
    300, 330, 420, 300, 180, 120, 30,
];

impl Game {
    pub fn map_name(&self, episode: i32, map: i32) -> String {
        if self.is_commercial() { format!("MAP{:02}", map) } else { format!("E{}M{}", episode, map) }
    }

    fn music_for_level(&self) -> usize {
        let name = if self.is_commercial() {
            let idx = super::super::data::MUSIC_NAMES.iter().position(|&n| n == "runnin").unwrap() + self.gamemap as usize - 1;
            if idx >= 68 {
                crate::fatal("no music for this map");
            }
            return idx;
        } else if self.gameepisode == 4 {
            ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"][(self.gamemap as usize).clamp(1, 9) - 1].to_string()
        } else {
            format!("e{}m{}", self.gameepisode, self.gamemap)
        };
        music_num(&name)
    }

    /// §4.1 starting a game
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        if self.paused {
            self.paused = false;
            self.sounds.push(SoundEvent::PauseMusic(false));
        }
        let skill = skill.min(4);
        let mut episode = episode;
        if self.gameversion >= GameVersion::Ultimate {
            if episode == 0 {
                episode = 4;
            }
        } else {
            episode = episode.clamp(1, 3);
        }
        if self.gamemode == GameMode::Shareware && episode > 1 {
            episode = 1;
        }
        let mut map = map.max(1);
        if !self.is_commercial() && map > 9 {
            map = 9;
        }
        self.rng.clear();
        // fast monsters (§4.4)
        if self.fastparm || (skill == 4 && self.prev_skill_for_fast != 4) {
            for s in 477..=489 {
                self.states[s].tics >>= 1;
            }
            self.mobjinfo[mt::BARON_SHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[mt::CACODEMON_SHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[mt::IMP_SHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.prev_skill_for_fast == 4 {
            for s in 477..=489 {
                self.states[s].tics <<= 1;
            }
            self.mobjinfo[mt::BARON_SHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[mt::CACODEMON_SHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[mt::IMP_SHOT].speed = 10 * FRACUNIT;
        }
        self.prev_skill_for_fast = skill;
        for p in 0..4 {
            self.players[p].playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.flow.automap_close = true;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        let skyname = if self.is_commercial() {
            if map < 12 { "SKY1" } else if map < 21 { "SKY2" } else { "SKY3" }.to_string()
        } else {
            format!("SKY{}", if (1..=4).contains(&episode) { episode } else { 1 })
        };
        self.skytexture = self.assets.texture_num_str(&skyname).unwrap_or(0);
        // rivals (kart §5)
        let nplayers = self.playeringame.iter().filter(|&&b| b).count();
        self.totalrivals = if self.nomonsters {
            0
        } else if let Some(n) = self.rivals_option {
            n.min(7)
        } else if self.netgame {
            8usize.saturating_sub(nplayers).min(7)
        } else {
            7
        };
        self.do_load_level();
    }

    /// §4.2 starting a level
    pub fn do_load_level(&mut self) {
        self.gamestate = GameState::Level;
        self.flow.melt_request = true;
        for p in 0..4 {
            // kart §4.2: starting values at every level start
            if self.playeringame[p] {
                self.players[p].playerstate = PlayerState::Reborn;
            }
            self.players[p].frags = [0; 4];
            self.players[p].turbo_marked = false;
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.paused = false;
        self.flow.automap_close = true;
        self.levelstarttic = self.gametic;
    }

    fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags_dummy();
        for p in 0..4 {
            self.players[p].killcount = 0;
            self.players[p].secretcount = 0;
            self.players[p].itemcount = 0;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.sounds.push(SoundEvent::StopAll);
        let mus = self.music_for_level();
        self.change_music(mus, true);
        self.leveltime = 0;
        let name = self.map_name(self.gameepisode, self.gamemap);
        if self.wad.check_num(&name).is_none() {
            crate::fatal(&format!("W_GetNumForName: {} not found!", name));
        }
        self.level = Level::load(&self.wad, &self.assets, &name);
        self.mobjs.clear();
        self.thinkers.clear();
        self.movers.clear();
        self.g = MapGlobals::default();
        self.activeceilings.clear();
        self.activeplats.clear();
        self.buttons.clear();
        self.kart = Default::default();
        self.course = Default::default();
        self.playerstarts = [None; 4];
        self.deathmatchstarts.clear();
        self.flow.player_spawned = [false; 4];
        self.place_things();
        if self.playerstarts[0].is_none() {
            crate::fatal("P_SpawnPlayer: player 0 start missing");
        }
        self.itemrespawnque.clear();
        self.spawn_specials();
        // kart §2.1
        self.open_doors();
        self.build_course();
        for li in 0..self.level.lines.len() {
            if matches!(self.level.lines[li].special, 11 | 51 | 52 | 124) {
                self.level.lines[li].special = 0;
            }
        }
        for s in 0..self.level.sectors.len() {
            if self.level.sectors[s].special == 11 {
                self.level.sectors[s].special = 0;
            }
        }
        self.fill_grid();
    }

    fn open_doors(&mut self) {
        const BACK: [i32; 10] = [1, 26, 27, 28, 31, 32, 33, 34, 117, 118];
        const TAGGED: [i32; 23] =
            [2, 4, 29, 46, 61, 63, 86, 90, 99, 103, 105, 106, 108, 109, 111, 112, 114, 115, 133, 134, 135, 136, 137];
        const CLEAR: [i32; 10] = [3, 16, 42, 50, 75, 76, 107, 110, 113, 116];
        let nl = self.level.lines.len();
        let mut raise = |g: &mut Game, s: usize| {
            let c = g.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
            if c > g.level.sectors[s].ceilingheight {
                g.level.sectors[s].ceilingheight = c;
            }
        };
        for li in 0..nl {
            let sp = self.level.lines[li].special;
            if BACK.contains(&sp) {
                if let Some(b) = self.level.lines[li].backsector {
                    raise(self, b);
                }
            } else if TAGGED.contains(&sp) {
                let tag = self.level.lines[li].tag;
                for s in 0..self.level.sectors.len() {
                    if self.level.sectors[s].tag == tag {
                        raise(self, s);
                    }
                }
            }
        }
        for li in 0..nl {
            let sp = self.level.lines[li].special;
            if BACK.contains(&sp) || TAGGED.contains(&sp) || CLEAR.contains(&sp) {
                self.level.lines[li].special = 0;
            }
        }
        for s in 0..self.level.sectors.len() {
            if matches!(self.level.sectors[s].special, 10 | 14) {
                self.level.sectors[s].special = 0;
            }
        }
    }

    /// Chapter 04 §5 with kart §2.1
    fn place_things(&mut self) {
        let things = self.level.things.clone();
        for mt_ in things {
            if !self.is_commercial() && matches!(mt_.type_, 64..=69 | 71 | 84 | 88 | 89) {
                break;
            }
            self.place_thing(mt_);
        }
    }

    fn place_thing(&mut self, th: MapThing) {
        if th.type_ == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(th);
            }
            return;
        }
        if th.type_ <= 0 {
            return;
        }
        if th.type_ <= 4 {
            self.playerstarts[(th.type_ - 1) as usize] = Some(th);
            return;
        }
        if !self.netgame && th.options & 16 != 0 {
            return;
        }
        let bit: i32 = match self.gameskill {
            s if s < 0 => 1 << 30,
            0 | 1 => 1,
            2 => 2,
            _ => 4,
        };
        if (th.options as i32) & bit == 0 {
            return;
        }
        let ty = match self.mobjinfo.iter().position(|i| i.doomednum == th.type_ as i32) {
            Some(t) => t,
            None => crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", th.type_, th.x, th.y)),
        };
        if self.deathmatch != 0 && self.mobjinfo[ty].flags & mf::NOT_IN_DEATHMATCH != 0 {
            return;
        }
        let f = self.mobjinfo[ty].flags;
        if f & mf::COUNTS_AS_KILL != 0 || matches!(ty, mt::LOST_SOUL | mt::ICON_OF_SIN | mt::CUBE_SPITTER | mt::CUBE_TARGET) {
            return;
        }
        let (ty, pack) = if f & mf::PICKUP != 0 { (mt::BACKPACK, true) } else { (ty, false) };
        let x = (th.x as i32) << 16;
        let y = (th.y as i32) << 16;
        let z = if self.mobjinfo[ty].flags & mf::HANGS_FROM_CEILING != 0 { mobj::ONCEILINGZ } else { ONFLOORZ };
        let id = self.spawn_mobj(x, y, z, ty);
        self.mobjs[id as usize].spawnpoint = th;
        self.mobjs[id as usize].pack = pack;
        if self.mobjs[id as usize].tics > 0 {
            let t = self.mobjs[id as usize].tics;
            self.mobjs[id as usize].tics = 1 + self.rng.p_random() % t;
        }
        let fl = self.mobjs[id as usize].flags;
        if fl & mf::COUNTS_AS_KILL != 0 {
            self.totalkills += 1;
        }
        if fl & mf::COUNTS_AS_ITEM != 0 {
            self.totalitems += 1;
        }
        self.mobjs[id as usize].angle = Game::mapthing_angle(th.angle);
        if th.options & 8 != 0 {
            self.mobjs[id as usize].flags |= mf::AMBUSH;
        }
    }

    /// Chapter 04 §1.1 with kart §4.1
    pub fn level_tic(&mut self) {
        if self.paused {
            return;
        }
        if self.menuactive && !self.netgame && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        for p in 0..4 {
            if self.playeringame[p] {
                self.player_think(p);
            }
        }
        self.rivals_tic();
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i].kind {
                ThinkerKind::Mobj(id) => {
                    if !self.mobjs[id as usize].removed {
                        self.mobj_thinker(id);
                    }
                }
                ThinkerKind::Mover(id) => self.run_mover(id),
            }
            i += 1;
        }
        self.race_tic();
        self.update_specials();
        if self.deathmatch == 2 {
            self.respawn_specials();
        }
        self.leveltime += 1;
        // drop removed objects from the order (keeps the order of the rest)
        if self.leveltime % 64 == 0 {
            let mobjs = &self.mobjs;
            self.thinkers.retain(|t| match t.kind {
                ThinkerKind::Mobj(id) => !mobjs[id as usize].removed,
                _ => true,
            });
        }
    }

    /// Chapter 04 §8.2
    fn respawn_specials(&mut self) {
        let (th, time) = match self.itemrespawnque.front() {
            Some(&v) => v,
            None => return,
        };
        if self.leveltime - time < 30 * 35 {
            return;
        }
        let x = (th.x as i32) << 16;
        let y = (th.y as i32) << 16;
        let sec = self.level.sector_at(x, y);
        let fz = self.level.sectors[sec].floorheight;
        let fog = self.spawn_mobj(x, y, fz, mt::ITEM_FOG);
        self.start_sound(Some(fog), sfx::ITMBK);
        let ty = match self.mobjinfo.iter().position(|i| i.doomednum == th.type_ as i32) {
            Some(t) => t,
            None => crate::fatal("P_RespawnSpecials: unknown type"),
        };
        let z = if self.mobjinfo[ty].flags & mf::HANGS_FROM_CEILING != 0 { mobj::ONCEILINGZ } else { ONFLOORZ };
        let id = self.spawn_mobj(x, y, z, ty);
        self.mobjs[id as usize].spawnpoint = th;
        self.mobjs[id as usize].angle = Game::mapthing_angle(th.angle);
        self.itemrespawnque.pop_front();
    }

    // ---------------- completing ----------------

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.is_commercial() && !self.has_map31);
        self.gameaction = GameAction::Completed;
    }

    /// kart §4.2: 140 tics after the race is over
    pub fn exit_level_race(&mut self) {
        self.exit_level();
    }

    /// §6.2 with kart §4.2
    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for p in 0..4 {
            if !self.playeringame[p] {
                continue;
            }
            let pl = &mut self.players[p];
            pl.powers = [0; NUMPOWERS];
            pl.cards = [false; 6];
            pl.extralight = 0;
            pl.fixedcolormap = 0;
            pl.damagecount = 0;
            pl.bonuscount = 0;
            if let Some(mo) = pl.mo {
                self.mobjs[mo as usize].flags &= !mf::SHADOWED;
            }
        }
        self.automapactive = false;
        self.flow.automap_close = true;
        let qualified = self.netgame || self.kart.qualified;
        self.note(if self.kart.qualified { "qualified" } else { "retry" });
        if !self.is_commercial() && self.gamemap == 8 && qualified {
            self.gameaction = GameAction::Victory;
            return;
        }
        if !self.is_commercial() && self.gamemap == 9 {
            for p in 0..4 {
                self.players[p].didsecret = true;
            }
        }
        let wm = &mut self.wminfo;
        wm.didsecret = self.players[self.consoleplayer].didsecret;
        wm.epsd = self.gameepisode - 1;
        wm.last = self.gamemap - 1;
        wm.qualified = self.kart.qualified;
        wm.retry = !qualified;
        // §6.3
        let next = if !qualified {
            self.gamemap - 1
        } else if self.is_commercial() {
            if self.secretexit {
                match self.gamemap {
                    15 => 30,
                    31 => 31,
                    _ => self.flow.next_map_memory,
                }
            } else {
                match self.gamemap {
                    31 | 32 => 15,
                    m => m,
                }
            }
        } else if self.secretexit {
            8
        } else if self.gamemap == 9 {
            match self.gameepisode {
                1 => 3,
                2 => 5,
                3 => 6,
                4 => 2,
                _ => self.flow.next_map_memory,
            }
        } else {
            self.gamemap
        };
        self.flow.next_map_memory = next;
        let commercial = self.is_commercial();
        let wm = &mut self.wminfo;
        wm.next = next;
        wm.maxkills = self.totalkills;
        wm.maxitems = self.totalitems;
        wm.maxsecret = self.totalsecret;
        wm.partime = if commercial {
            35 * PARS2.get((self.gamemap - 1) as usize).copied().unwrap_or(0)
        } else if (1..=3).contains(&self.gameepisode) {
            35 * PARS1[self.gameepisode as usize][self.gamemap as usize]
        } else {
            35 * PARS2.get(self.gamemap as usize).copied().unwrap_or(0)
        };
        wm.pnum = self.consoleplayer;
        for p in 0..4 {
            wm.plyr[p] = WbPlayer {
                in_game: self.playeringame[p],
                kills: self.players[p].killcount,
                items: self.players[p].itemcount,
                secrets: self.players[p].secretcount,
                time: self.leveltime,
                frags: self.players[p].frags,
            };
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        // the results page (kart §8)
        self.flow.wi_clock = 0;
        self.flow.wi_hurry = false;
        for p in 0..4 {
            self.flow.wi_attackdown[p] = self.players[p].attackdown;
            self.flow.wi_usedown[p] = self.players[p].usedown;
        }
        self.sounds.push(SoundEvent::Start { origin: SoundOrigin::None, sfx: sfx::BAREXP, x: 0, y: 0 });
    }

    fn results_tic(&mut self) {
        self.flow.wi_clock += 1;
        if self.flow.wi_clock == 1 {
            let m = if self.is_commercial() { "dm2int" } else { "inter" };
            self.change_music(music_num(m), true);
        }
        for p in 0..4 {
            if !self.playeringame[p] {
                continue;
            }
            let b = self.players[p].cmd.buttons;
            if b & BT_ATTACK != 0 {
                if !self.flow.wi_attackdown[p] {
                    self.flow.wi_hurry = true;
                }
                self.flow.wi_attackdown[p] = true;
            } else {
                self.flow.wi_attackdown[p] = false;
            }
            if b & BT_USE != 0 {
                if !self.flow.wi_usedown[p] {
                    self.flow.wi_hurry = true;
                }
                self.flow.wi_usedown[p] = true;
            } else {
                self.flow.wi_usedown[p] = false;
            }
            self.players[p].attackdown = self.flow.wi_attackdown[p];
            self.players[p].usedown = self.flow.wi_usedown[p];
        }
        if self.flow.wi_clock >= 35 && self.flow.wi_hurry {
            self.flow.wi_hurry = false;
            self.sounds.push(SoundEvent::Start { origin: SoundOrigin::None, sfx: sfx::SGCOCK, x: 0, y: 0 });
            self.world_done();
        }
    }

    /// §6.4
    fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.is_commercial() && !self.wminfo.retry {
            let text = match self.gamemap {
                6 | 11 | 20 | 30 => true,
                15 | 31 => self.secretexit,
                _ => false,
            };
            if text {
                self.gameaction = GameAction::Nothing;
                self.start_finale();
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ---------------- finale ----------------

    pub fn start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        self.flow.automap_close = true;
        let (key, flat, bg) = if self.is_commercial() {
            match self.gamemap {
                6 => ("finale MAP06", "SLIME16", "BGFLAT06"),
                11 => ("finale MAP11", "RROCK14", "BGFLAT11"),
                20 => ("finale MAP20", "RROCK07", "BGFLAT20"),
                30 => ("finale MAP30", "RROCK17", "BGFLAT30"),
                15 => ("finale MAP15", "RROCK13", "BGFLAT15"),
                31 => ("finale MAP31", "RROCK19", "BGFLAT31"),
                _ => ("finale MAP06", "SLIME16", "BGFLAT06"),
            }
        } else {
            match self.gameepisode {
                1 => ("finale E1", "FLOOR4_8", "BGFLATE1"),
                2 => ("finale E2", "SFLR6_1", "BGFLATE2"),
                3 => ("finale E3", "MFLR8_4", "BGFLATE3"),
                _ => ("finale E4", "MFLR8_3", "BGFLATE4"),
            }
        };
        self.change_music(music_num(if self.is_commercial() { "read_m" } else { "victor" }), true);
        self.flow.finale_text = self.text(key);
        self.flow.finale_flat = self.texts.get(bg).cloned().unwrap_or_else(|| flat.to_string());
        self.flow.finale_stage = FinaleStage::Text;
        self.flow.finale_count = 0;
    }

    fn finale_tic(&mut self) {
        if self.is_commercial() && self.flow.finale_count > 50 {
            let any = (0..4).any(|p| self.players[p].cmd.buttons != 0);
            if any {
                if self.gamemap == 30 {
                    self.start_cast();
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        self.flow.finale_count += 1;
        if self.flow.finale_stage == FinaleStage::Cast {
            self.cast_tic();
            return;
        }
        if self.is_commercial() {
            return;
        }
        if self.flow.finale_stage == FinaleStage::Text
            && self.flow.finale_count > self.flow.finale_text.len() as i32 * 3 + 250
        {
            self.flow.finale_count = 0;
            self.flow.finale_stage = FinaleStage::ArtScreen;
            self.flow.melt_request = true;
            if self.gameepisode == 3 {
                self.change_music(music_num("bunny"), false);
            }
        }
    }

    fn start_cast(&mut self) {
        self.flow.melt_request = true;
        self.flow.finale_stage = FinaleStage::Cast;
        self.flow.cast_num = 0;
        let info = self.mobjinfo[CAST_ORDER[0].1];
        self.flow.cast_state = info.seestate;
        self.flow.cast_tics = self.states[info.seestate].tics;
        self.flow.cast_deathstate = false;
        self.flow.cast_frames = 0;
        self.flow.cast_onmelee = false;
        self.flow.cast_attacking = false;
        self.change_music(music_num("evil"), true);
    }

    fn cast_sound(&mut self, sfx: usize) {
        if sfx != 0 {
            self.sounds.push(SoundEvent::Start { origin: SoundOrigin::None, sfx, x: 0, y: 0 });
        }
    }

    /// a key during the cast (chapter 10 §6.3)
    pub fn cast_key(&mut self) {
        if self.flow.finale_stage != FinaleStage::Cast || self.flow.cast_deathstate {
            return;
        }
        let info = self.mobjinfo[CAST_ORDER[self.flow.cast_num].1];
        self.flow.cast_deathstate = true;
        self.flow.cast_state = info.deathstate;
        self.flow.cast_tics = self.states[info.deathstate].tics;
        self.flow.cast_frames = 0;
        self.flow.cast_attacking = false;
        self.cast_sound(info.deathsound);
    }

    fn cast_tic(&mut self) {
        let f = &mut self.flow;
        f.cast_tics -= 1;
        if f.cast_tics > 0 {
            return;
        }
        let st = self.states[self.flow.cast_state];
        if st.tics == -1 || st.next == 0 {
            let f = &mut self.flow;
            f.cast_num = (f.cast_num + 1) % CAST_ORDER.len();
            f.cast_deathstate = false;
            let info = self.mobjinfo[CAST_ORDER[f.cast_num].1];
            self.cast_sound(info.seesound);
            self.flow.cast_state = info.seestate;
            self.flow.cast_frames = 0;
        } else {
            let mut skip_to_6 = false;
            if self.flow.cast_state == 154 {
                self.flow.cast_attacking = false;
                self.flow.cast_frames = 0;
                let info = self.mobjinfo[CAST_ORDER[self.flow.cast_num].1];
                self.flow.cast_state = info.seestate;
                skip_to_6 = true;
            }
            if !skip_to_6 {
                let ns = st.next as usize;
                self.flow.cast_state = ns;
                self.flow.cast_frames += 1;
                let snd = match ns {
                    154 => sfx_num("dshtgn"),
                    185 | 218 => sfx_num(if ns == 185 { "pistol" } else { "shotgn" }),
                    256 => sfx_num("vilatk"),
                    336 => sfx_num("skeswg"),
                    338 => sfx_num("skepch"),
                    340 => sfx_num("skeatk"),
                    377 | 380 | 383 | 505 | 538 | 567 => sfx_num("firsht"),
                    417..=419 | 616 | 617 => sfx_num("shotgn"),
                    454 => sfx_num("claw"),
                    486 => sfx_num("sgtatk"),
                    590 | 710 => sfx_num("sklatk"),
                    648 => sfx_num("plasma"),
                    685 | 687 | 689 => sfx_num("rlaunc"),
                    _ => 0,
                };
                self.cast_sound(snd);
                let info = self.mobjinfo[CAST_ORDER[self.flow.cast_num].1];
                if self.flow.cast_frames == 12 {
                    self.flow.cast_attacking = true;
                    let (first, second) = if self.flow.cast_onmelee {
                        (info.meleestate, info.missilestate)
                    } else {
                        (info.missilestate, info.meleestate)
                    };
                    self.flow.cast_onmelee = !self.flow.cast_onmelee;
                    self.flow.cast_state = if first != 0 { first } else { second };
                }
                if self.flow.cast_attacking && (self.flow.cast_frames == 24 || self.flow.cast_state == info.seestate) {
                    self.flow.cast_attacking = false;
                    self.flow.cast_frames = 0;
                    self.flow.cast_state = info.seestate;
                }
            }
        }
        let t = self.states[self.flow.cast_state].tics;
        self.flow.cast_tics = if t == -1 { 15 } else { t };
    }

    // ---------------- title loop (§7) ----------------

    pub fn start_title(&mut self) {
        self.flow.demosequence = -1;
        self.flow.advancedemo = true;
    }

    fn do_advance_demo(&mut self) {
        self.players[self.consoleplayer].playerstate = PlayerState::Live;
        self.flow.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let steps = if self.gameversion == GameVersion::Ultimate || self.gameversion == GameVersion::Final { 7 } else { 6 };
        self.flow.demosequence = (self.flow.demosequence + 1) % steps;
        let doom2 = self.is_commercial();
        match self.flow.demosequence {
            0 => {
                self.flow.pagetic = if doom2 { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.flow.pagename = "TITLEPIC".into();
                self.change_music(music_num(if doom2 { "dm2ttl" } else { "intro" }), false);
            }
            1 => self.defer_play_demo("DEMO1"),
            2 => {
                self.flow.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.flow.pagename = "CREDIT".into();
            }
            3 => self.defer_play_demo("DEMO2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if doom2 {
                    self.flow.pagetic = 35 * 11;
                    self.flow.pagename = "TITLEPIC".into();
                    self.change_music(music_num("dm2ttl"), false);
                } else {
                    self.flow.pagetic = 200;
                    self.flow.pagename = if self.gameversion >= GameVersion::Ultimate { "CREDIT" } else { "HELP2" }.into();
                }
            }
            5 => self.defer_play_demo("DEMO3"),
            _ => self.defer_play_demo("DEMO4"),
        }
    }

    fn page_tic(&mut self) {
        self.flow.pagetic -= 1;
        if self.flow.pagetic < 0 {
            self.flow.advancedemo = true;
        }
    }

    // ---------------- one tic (§3.1) ----------------

    /// Runs one tic with the commands made for it (index = player).
    pub fn ticker(&mut self, made: [TicCmd; 4]) {
        if self.flow.advancedemo {
            self.do_advance_demo();
        }
        for p in 0..4 {
            if self.playeringame[p] && self.players[p].playerstate == PlayerState::Reborn && self.gamestate == GameState::Level {
                if !self.netgame {
                    self.gameaction = GameAction::LoadLevel;
                } else {
                    self.players[p].playerstate = PlayerState::Live;
                }
            }
        }
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::LoadGame | GameAction::SaveGame => self.gameaction = GameAction::Nothing,
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => self.start_finale(),
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Screenshot => {
                    self.flow.screenshot_request = true;
                    self.players[self.consoleplayer].message = Some(self.text("screenshot"));
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::Nothing => {}
            }
        }
        // commands
        for p in 0..4 {
            if !self.playeringame[p] {
                continue;
            }
            self.players[p].cmd = made[p];
            if self.demoplayback {
                self.read_demo_cmd(p);
                if !self.demoplayback && self.flow.quit {
                    return;
                }
            }
            if self.demorecording {
                self.write_demo_cmd(p);
            }
            if self.players[p].cmd.forwardmove > 50 {
                self.players[p].turbo_marked = true;
            }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == p && self.players[p].turbo_marked {
                let colors = ["Green", "Indigo", "Brown", "Red"];
                let msg = self.text("turbo").replace("%s", &format!("{}: ", colors[p]));
                self.players[self.consoleplayer].message = Some(msg);
                self.players[p].turbo_marked = false;
            }
        }
        if self.flow.quit {
            return;
        }
        // pause and save buttons
        for p in 0..4 {
            if !self.playeringame[p] {
                continue;
            }
            let b = self.players[p].cmd.buttons;
            if b & BT_SPECIAL != 0 && b & 3 == BTS_PAUSE {
                self.paused = !self.paused;
                self.sounds.push(SoundEvent::PauseMusic(self.paused));
            }
        }
        match self.gamestate {
            GameState::Level => self.level_tic(),
            GameState::Intermission => self.results_tic(),
            GameState::Finale => self.finale_tic(),
            GameState::DemoScreen => self.page_tic(),
        }
        self.gametic += 1;
    }

    /// §4.3: a new game from the menu or a cheat
    pub fn defer_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    fn do_new_game(&mut self) {
        self.demoplayback = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame = [true, false, false, false];
        self.consoleplayer = 0;
        self.displayplayer = 0;
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.gameaction = GameAction::Nothing;
        self.init_new(self.d_skill, self.d_episode, self.d_map);
    }
}

impl WbStartStruct {
    fn maxfrags_dummy(&mut self) {}
}

pub fn music_num(name: &str) -> usize {
    crate::data::MUSIC_NAMES.iter().position(|&n| n == name).unwrap_or(1)
}

pub fn sfx_num(name: &str) -> usize {
    crate::data::SOUNDS.iter().position(|s| s.name == name).unwrap_or(0)
}
