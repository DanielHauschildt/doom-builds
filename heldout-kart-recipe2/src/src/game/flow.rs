//! Chapter 01: tics, starting games and levels, exits, the results page, the finale and the title loop.
#![allow(dead_code)]
use super::defs::*;
use super::kart::Race;
use super::sound::{sfx, Source, SoundState};
use super::*;
use crate::assets::Assets;
use crate::wad::Wad;

#[derive(Clone, Copy, Default)]
pub struct Anim {
    pub istexture: bool,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FinaleStage {
    Text,
    EndPic,
    Cast,
}

#[derive(Clone, Default)]
pub struct Results {
    pub clock: i32,
    pub hurry: bool,
    pub epsd: i32,
    pub last: i32,
    pub next: i32,
    pub qualified: bool,
    /// racer rows in position order: (name, best lap, total or None, is local)
    pub rows: Vec<(String, Option<i32>, Option<i32>, bool)>,
}

#[derive(Clone)]
pub struct Finale {
    pub stage: FinaleStage,
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub cast_num: usize,
    pub cast_state: usize,
    pub cast_tics: i32,
    pub cast_frames: i32,
    pub cast_death: bool,
    pub cast_onmelee: bool,
    pub cast_attacking: bool,
    pub last_end_n: i32,
}

pub struct FlowState {
    pub skyflatnum: i32,
    pub in_change_sector: bool,
    pub bestslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub slidemo: MobjId,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub tex_heights: Vec<i32>,
    pub switchlist: Vec<usize>,
    pub anims: Vec<Anim>,
    pub texturetranslation: Vec<usize>,
    pub flattranslation: Vec<i32>,
    pub initial_health: i32,
    pub initial_bullets: i32,
    // title loop
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    pub advancedemo: bool,
    // completed level
    pub results: Results,
    pub finale: Option<Finale>,
    pub retry: bool,
    // requests
    pub new_game: (i32, i32, i32),
    pub wipe: bool,
    pub quit: Option<String>,
    pub turbo_scale: i32,
    pub turn_carry: i16,
    pub last_next_map: i32,
    pub automap_hides: bool,
    pub has_map31: bool,
}

pub const CAST_ORDER: [(&str, usize); 17] = [
    ("cast zombieman", 1),
    ("cast shotgun guy", 2),
    ("cast heavy weapon dude", 10),
    ("cast imp", 11),
    ("cast demon", 12),
    ("cast lost soul", 18),
    ("cast cacodemon", 14),
    ("cast hell knight", 17),
    ("cast baron", 15),
    ("cast arachnotron", 20),
    ("cast pain elemental", 22),
    ("cast revenant", 5),
    ("cast mancubus", 8),
    ("cast arch-vile", 3),
    ("cast spider mastermind", 19),
    ("cast cyberdemon", 21),
    ("cast player", 0),
];

impl Game {
    pub fn new(wad: &Wad, assets: &Assets, info: Info, gamemode: GameMode, version: GameVersion) -> Game {
        let mut switchlist = Vec::new();
        let episode = match gamemode {
            GameMode::Shareware => 1,
            GameMode::Registered | GameMode::Retail => 2,
            GameMode::Commercial => 3,
        };
        for (a, b, e) in crate::data::SWITCHES.iter() {
            if *e <= episode {
                if let (Some(x), Some(y)) = (assets.check_texture(a), assets.check_texture(b)) {
                    switchlist.push(x);
                    switchlist.push(y);
                }
            }
        }
        let mut anims = Vec::new();
        for (tex, start, end, speed) in crate::data::ANIMS.iter() {
            if *tex {
                if let (Some(s), Some(e)) = (assets.check_texture(start), assets.check_texture(end)) {
                    let n = e as i32 - s as i32 + 1;
                    if n < 2 {
                        crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", start, end));
                    }
                    anims.push(Anim { istexture: true, basepic: s as i32, numpics: n, speed: *speed });
                }
            } else if wad.check_num(start).is_some() {
                let s = assets.flat_num(wad, start);
                let e = assets.flat_num(wad, end);
                let n = e - s + 1;
                if n < 2 {
                    crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", start, end));
                }
                anims.push(Anim { istexture: false, basepic: s, numpics: n, speed: *speed });
            }
        }
        let slow_flat: Vec<bool> = (0..assets.numflats.max(0))
            .map(|i| {
                let n = assets.flat_name(wad, i).to_lowercase();
                ["nukage", "fwater", "swater", "lava", "blood", "slime"].iter().any(|p| n.starts_with(p))
            })
            .collect();
        let mut sound = SoundState::default();
        sound.load_lengths(wad);
        let doom2 = gamemode == GameMode::Commercial;
        Game {
            info,
            rng: Rng::default(),
            gamemode,
            version,
            doom2,
            gameskill: 2,
            gameepisode: 1,
            gamemap: 1,
            deathmatch: 0,
            netgame: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            respawnmonsters: false,
            prev_skill_for_fast: 0,
            playeringame: [true, false, false, false],
            consoleplayer: 0,
            displayplayer: 0,
            players: Default::default(),
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            paused: false,
            usergame: false,
            gametic: 0,
            leveltime: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            wminfo_next: 0,
            secretexit: false,
            d_skill: 2,
            d_episode: 1,
            d_map: 1,
            skytexture: 0,
            rivals_param: -1,
            num_rivals: 7,
            menuactive: false,
            demoplayback: false,
            demorecording: false,
            singledemo: false,
            timingdemo: false,
            viewactive: true,
            automapactive: false,
            nodrawers: false,
            sectors: vec![],
            sides: vec![],
            lines: vec![],
            segs: vec![],
            subsectors: vec![],
            nodes: vec![],
            vertexes: vec![],
            linebuffer: vec![],
            reject: vec![],
            bmaporgx: 0,
            bmaporgy: 0,
            bmapwidth: 0,
            bmapheight: 0,
            blockmap: vec![],
            blocklinks: vec![],
            mapthings: vec![],
            mobjs: vec![],
            thinkers: vec![],
            validcount: 0,
            playerstarts: [None; 4],
            deathmatchstarts: vec![],
            itemrespawnque: Default::default(),
            bodyque: vec![],
            activeceilings: [None; 30],
            activeplats: [None; 30],
            buttonlist: [spec::Button::default(); 16],
            scrollers: vec![],
            levelTimer: false,
            levelTimeCount: 0,
            timelimit: 0,
            tmthing: NONE,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: None,
            spechit: vec![],
            numspechit: 0,
            floatok: false,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            attackrange: 0,
            linetarget: None,
            crushchange: false,
            nofit: false,
            onground: false,
            blocking_mobj: None,
            bombsource: None,
            bombspot: NONE,
            bombdamage: 0,
            sight_zstart: 0,
            sight_topslope: 0,
            sight_bottomslope: 0,
            sight_trace: Default::default(),
            sight_t2x: 0,
            sight_t2y: 0,
            race: Race::default(),
            sound,
            demo: Default::default(),
            cheats: Default::default(),
            flow: FlowState {
                skyflatnum: assets.skyflatnum,
                in_change_sector: false,
                bestslidefrac: 0,
                bestslideline: None,
                slidemo: NONE,
                tmxmove: 0,
                tmymove: 0,
                tex_heights: assets.textures.iter().map(|t| t.height << 16).collect(),
                switchlist,
                anims,
                texturetranslation: (0..assets.textures.len()).collect(),
                flattranslation: (0..assets.numflats.max(0)).collect(),
                initial_health: 100,
                initial_bullets: 50,
                demosequence: -1,
                pagetic: 0,
                pagename: String::new(),
                advancedemo: false,
                results: Results::default(),
                finale: None,
                retry: false,
                new_game: (2, 1, 1),
                wipe: false,
                quit: None,
                turbo_scale: 100,
                turn_carry: 0,
                last_next_map: 1,
                automap_hides: false,
                has_map31: wad.check_num("MAP31").is_some(),
            },
            levelstarttic: 0,
            automap_seen_dirty: false,
            slow_flat,
            local_cmd: TicCmd::default(),
            input_cleared: false,
            trace: false,
        }
    }

    // ---- chapter 01 §4 ----
    /// §4.1
    pub fn init_new(&mut self, wad: &Wad, assets: &Assets, skill: i32, episode: i32, map: i32) {
        if self.paused {
            self.paused = false;
            self.sound.events.push(sound::SoundEvent::MusicPause(false));
        }
        let skill = skill.min(4);
        let mut episode = episode;
        if self.version >= GameVersion::Ultimate {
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
        if !self.doom2 && map > 9 {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        // fast monsters (§4.4)
        let prev = self.prev_skill_for_fast;
        if self.fastparm || (skill == 4 && prev != 4) {
            for s in 477..=489 {
                self.info.states[s].tics >>= 1;
            }
            self.info.mobjinfo[MT_BRUISERSHOT].speed = 20 * FRACUNIT;
            self.info.mobjinfo[MT_HEADSHOT].speed = 20 * FRACUNIT;
            self.info.mobjinfo[MT_TROOPSHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && prev == 4 {
            for s in 477..=489 {
                self.info.states[s].tics <<= 1;
            }
            self.info.mobjinfo[MT_BRUISERSHOT].speed = 15 * FRACUNIT;
            self.info.mobjinfo[MT_HEADSHOT].speed = 10 * FRACUNIT;
            self.info.mobjinfo[MT_TROOPSHOT].speed = 10 * FRACUNIT;
        }
        self.prev_skill_for_fast = skill;
        for p in self.players.iter_mut() {
            p.playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        self.flow.automap_hides = false;
        let skyname = if self.doom2 {
            if map < 12 { "SKY1" } else if map < 21 { "SKY2" } else { "SKY3" }
        } else {
            match episode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = assets.check_texture(skyname).unwrap_or(0);
        self.load_level(wad, assets);
    }

    /// §4.2
    pub fn load_level(&mut self, wad: &Wad, assets: &Assets) {
        self.gamestate = GameState::Level;
        self.flow.wipe = true;
        for p in 0..4 {
            if self.playeringame[p] && self.players[p].playerstate == PlayerState::Dead {
                self.players[p].playerstate = PlayerState::Reborn;
            }
            self.players[p].frags = [0; 4];
            self.players[p].turbo_marked = false;
        }
        self.flow.retry = false;
        self.setup_level(wad, assets);
        self.levelstarttic = self.gametic;
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.input_cleared = true;
        self.paused = false;
        self.cheats.on_level_start();
    }

    // ---- §3.1: one tic ----
    pub fn ticker(&mut self, wad: &Wad, assets: &Assets) {
        if self.flow.advancedemo {
            self.do_advance_demo(wad, assets);
        }
        // §3.1 step 3: rebirth (players never die in the variant, but keep the rule)
        for p in 0..4 {
            if self.playeringame[p] && self.players[p].playerstate == PlayerState::Reborn && self.gamestate == GameState::Level {
                if !self.netgame {
                    self.gameaction = GameAction::LoadLevel;
                }
            }
        }
        // step 4: pending changes
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.load_level(wad, assets),
                GameAction::NewGame => {
                    self.gameaction = GameAction::Nothing;
                    self.demoplayback = false;
                    self.netgame = false;
                    self.deathmatch = 0;
                    self.playeringame = [true, false, false, false];
                    self.respawnparm = false;
                    self.fastparm = false;
                    self.nomonsters = false;
                    self.consoleplayer = 0;
                    self.compute_rivals();
                    let (s, e, m) = self.flow.new_game;
                    self.init_new(wad, assets, s, e, m);
                }
                GameAction::LoadGame => {
                    // there are no saved games: loading ends as in chapter 12 §6.1 step 2
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::SaveGame => self.gameaction = GameAction::Nothing,
                GameAction::PlayDemo => self.do_play_demo(wad, assets),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => self.start_finale(true),
                GameAction::WorldDone => self.do_world_done(wad, assets),
                GameAction::Screenshot => {
                    self.gameaction = GameAction::Nothing;
                    let t = self.info.text("screenshot");
                    let cp = self.consoleplayer;
                    self.message(cp, &t);
                }
                GameAction::Nothing => {}
            }
            if self.flow.quit.is_some() {
                return;
            }
        }
        // step 5: commands
        for p in 0..4 {
            if !self.playeringame[p] {
                continue;
            }
            let mut cmd = if p == self.consoleplayer { self.local_cmd } else { self.players[p].cmd };
            if p == self.consoleplayer && self.demorecording {
                // turn rounding (§2.5 step 14)
                let sum = (cmd.angleturn as i32 + self.flow.turn_carry as i32) as i16;
                let rounded = ((sum as i32 + 128) & !255) as i16;
                self.flow.turn_carry = sum.wrapping_sub(rounded);
                cmd.angleturn = rounded;
            }
            self.players[p].cmd = cmd;
            if self.demoplayback {
                if !self.read_demo_cmd(p) {
                    self.check_demo_status();
                    if self.flow.quit.is_some() {
                        return;
                    }
                    if !self.demoplayback {
                        // the rest of the tic runs; player 0 acts on local input
                        if p == 0 {
                            self.players[0].cmd = self.local_cmd;
                        }
                        break;
                    }
                }
            }
            if self.demorecording {
                if !self.write_demo_cmd(p) {
                    return;
                }
            }
            if self.players[p].cmd.forwardmove as i32 > 50 {
                self.players[p].turbo_marked = true;
            }
            if self.gametic % 32 == 0 && ((self.gametic / 32) % 4) as usize == p && self.players[p].turbo_marked {
                const COLORS: [&str; 4] = ["Green", "Indigo", "Brown", "Red"];
                let cp = self.consoleplayer;
                let t = format!("{}:  is turbo!", COLORS[p]);
                self.message(cp, &t);
                self.players[p].turbo_marked = false;
            }
        }
        // step 6: pause and save buttons
        for p in 0..4 {
            if !self.playeringame[p] {
                continue;
            }
            let b = self.players[p].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        self.sound.events.push(sound::SoundEvent::MusicPause(self.paused));
                    }
                    BTS_SAVEGAME => {
                        // no saved games exist in the variant; nothing is written
                    }
                    _ => {}
                }
            }
        }
        // step 7
        match self.gamestate {
            GameState::Level => self.level_ticker(),
            GameState::Intermission => self.results_ticker(),
            GameState::Finale => self.finale_ticker(),
            GameState::DemoScreen => self.page_ticker(),
        }
        self.gametic += 1;
    }

    /// The level (§3.1 "the level").
    fn level_ticker(&mut self) {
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
        self.run_thinkers();
        self.race_tic();
        self.update_specials();
        self.leveltime += 1;
    }

    /// Chapter 04 §9.2 with the variant's racer tic in step 4.
    fn player_think(&mut self, p: usize) {
        let mo = self.players[p].mo;
        if mo == NONE {
            return;
        }
        if self.players[p].cheats & CF_NOCLIP != 0 {
            self.mo_mut(mo).flags |= MF_NOCLIP;
        } else {
            self.mo_mut(mo).flags &= !MF_NOCLIP;
        }
        if self.mo(mo).flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[p].cmd;
            c.angleturn = 0;
            c.forwardmove = 100;
            c.sidemove = 0;
            self.mo_mut(mo).flags &= !MF_JUSTATTACKED;
        }
        if self.players[p].playerstate == PlayerState::Dead {
            return;
        }
        // step 4
        self.player_racer_tic(p);
        // step 5
        self.calc_height(p);
        // step 6
        let sec = self.subsectors[self.mo(mo).subsector].sector;
        if self.sectors[sec].special != 0 {
            self.player_in_special_sector(p);
        }
        // step 7
        if self.players[p].cmd.buttons & BT_SPECIAL != 0 {
            self.players[p].cmd.buttons = 0;
        }
        // step 9
        if self.players[p].cmd.buttons & BT_USE != 0 {
            if !self.players[p].usedown {
                self.use_lines(mo);
                self.players[p].usedown = true;
            }
        } else {
            self.players[p].usedown = false;
        }
        // step 11
        let pl = &mut self.players[p];
        if pl.powers[PW_STRENGTH] != 0 {
            pl.powers[PW_STRENGTH] += 1;
        }
        if pl.powers[PW_INVULNERABILITY] != 0 {
            pl.powers[PW_INVULNERABILITY] -= 1;
        }
        if pl.powers[PW_INVISIBILITY] != 0 {
            pl.powers[PW_INVISIBILITY] -= 1;
        }
        if pl.powers[PW_INFRARED] != 0 {
            pl.powers[PW_INFRARED] -= 1;
        }
        if pl.powers[PW_IRONFEET] != 0 {
            pl.powers[PW_IRONFEET] -= 1;
        }
        if pl.damagecount != 0 {
            pl.damagecount -= 1;
        }
        if pl.bonuscount != 0 {
            pl.bonuscount -= 1;
        }
        pl.fixedcolormap = 0;
    }

    /// Chapter 04 §9.4 (only for the eye; never read by the game).
    fn calc_height(&mut self, p: usize) {
        let mo = self.players[p].mo;
        let m = self.mo(mo).clone();
        let mut bob = fixed_mul(m.momx, m.momx).wrapping_add(fixed_mul(m.momy, m.momy)) >> 2;
        if bob > 16 * FRACUNIT {
            bob = 16 * FRACUNIT;
        }
        let pl = &mut self.players[p];
        pl.bob = bob;
        if !self.onground {
            pl.viewz = m.z.wrapping_add(pl.viewheight);
            return;
        }
        pl.viewheight = pl.viewheight.wrapping_add(pl.deltaviewheight);
        if pl.viewheight > VIEWHEIGHT {
            pl.viewheight = VIEWHEIGHT;
            pl.deltaviewheight = 0;
        }
        if pl.viewheight < VIEWHEIGHT / 2 {
            pl.viewheight = VIEWHEIGHT / 2;
            if pl.deltaviewheight <= 0 {
                pl.deltaviewheight = 1;
            }
        }
        if pl.deltaviewheight != 0 {
            pl.deltaviewheight += FRACUNIT / 4;
            if pl.deltaviewheight == 0 {
                pl.deltaviewheight = 1;
            }
        }
        let angle = ((FINEANGLES as i32 / 20).wrapping_mul(self.leveltime) & FINEMASK as i32) as usize;
        let b = fixed_mul(bob / 2, finesine(angle));
        pl.viewz = m.z.wrapping_add(pl.viewheight).wrapping_add(b);
        if pl.viewz > m.ceilingz - 4 * FRACUNIT {
            pl.viewz = m.ceilingz - 4 * FRACUNIT;
        }
    }

    // ---- §6 ----
    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }
    pub fn secret_exit_level(&mut self) {
        let has31 = !self.doom2 || self.flow.has_map31;
        self.secretexit = has31;
        self.gameaction = GameAction::Completed;
    }

    /// §6.2 with the variant's qualification (§4.2).
    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for p in 0..4 {
            if self.playeringame[p] {
                let pl = &mut self.players[p];
                pl.powers = [0; NUMPOWERS];
                pl.cards = [false; 6];
                if pl.mo != NONE {
                    let mo = pl.mo;
                    self.mo_mut(mo).flags &= !MF_SHADOW;
                }
                let pl = &mut self.players[p];
                pl.extralight = 0;
                pl.fixedcolormap = 0;
                pl.damagecount = 0;
                pl.bonuscount = 0;
            }
        }
        self.automapactive = false;
        self.flow.automap_hides = true;
        let qualified = self.netgame || self.qualified();
        self.flow.retry = !qualified;
        if !self.doom2 && self.gamemap == 8 && qualified {
            self.gameaction = GameAction::Victory;
            return;
        }
        if !self.doom2 && self.gamemap == 9 {
            for p in self.players.iter_mut() {
                p.didsecret = true;
            }
        }
        // §6.3
        let next = if self.flow.retry {
            self.gamemap
        } else if !self.doom2 {
            if self.secretexit {
                9
            } else if self.gamemap == 9 {
                match self.gameepisode {
                    1 => 4,
                    2 => 6,
                    3 => 7,
                    4 => 3,
                    _ => self.flow.last_next_map,
                }
            } else {
                self.gamemap + 1
            }
        } else if self.secretexit {
            match self.gamemap {
                15 => 31,
                31 => 32,
                _ => self.flow.last_next_map,
            }
        } else {
            match self.gamemap {
                31 | 32 => 16,
                _ => self.gamemap + 1,
            }
        };
        self.flow.last_next_map = next;
        self.wminfo_next = next;
        // the results page (§8)
        let mut rows = Vec::new();
        for &r in &self.race.order {
            let rc = &self.race.racers[r];
            let name = match rc.player {
                Some(p) => format!("PLAYER {}", p + 1),
                None => kart::RIVAL_NAMES[rc.rival.unwrap_or(0)].to_uppercase(),
            };
            rows.push((name, rc.best_lap, if rc.finished { Some(rc.finish_time) } else { None }, rc.player == Some(self.consoleplayer)));
        }
        self.flow.results = Results {
            clock: 0,
            hurry: false,
            epsd: self.gameepisode,
            last: self.gamemap,
            next,
            qualified,
            rows,
        };
        self.gamestate = GameState::Intermission;
        self.flow.wipe = true;
        self.start_sound(Source::Nowhere, sfx("barexp"));
    }

    fn results_ticker(&mut self) {
        let r = &mut self.flow.results;
        r.clock += 1;
        let first = r.clock == 1;
        if first {
            let m = if self.doom2 { "dm2int" } else { "inter" };
            self.change_music(m, true);
        }
        for p in 0..4 {
            if !self.playeringame[p] {
                continue;
            }
            let b = self.players[p].cmd.buttons;
            let pl = &mut self.players[p];
            if b & BT_ATTACK != 0 {
                if !pl.attackdown {
                    self.flow.results.hurry = true;
                }
                pl.attackdown = true;
            } else {
                pl.attackdown = false;
            }
            let pl = &mut self.players[p];
            if b & BT_USE != 0 {
                if !pl.usedown {
                    self.flow.results.hurry = true;
                }
                pl.usedown = true;
            } else {
                pl.usedown = false;
            }
        }
        if self.flow.results.clock >= 35 && self.flow.results.hurry {
            self.flow.results.hurry = false;
            self.start_sound(Source::Nowhere, sfx("sgcock"));
            self.world_done();
        }
    }

    /// §6.4
    fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.doom2 && !self.flow.retry {
            let m = self.gamemap;
            let text = match m {
                6 | 11 | 20 | 30 => true,
                15 | 31 => self.secretexit,
                _ => false,
            };
            if text {
                self.start_finale(false);
            }
        }
    }

    fn do_world_done(&mut self, wad: &Wad, assets: &Assets) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo_next;
        self.flow.automap_hides = false;
        self.load_level(wad, assets);
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ---- finale (chapter 10 §6) ----
    fn start_finale(&mut self, _victory: bool) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        let (key, flat, bg) = if self.doom2 {
            match self.gamemap {
                6 => ("finale MAP06", "SLIME16", "BGFLAT06"),
                11 => ("finale MAP11", "RROCK14", "BGFLAT11"),
                20 => ("finale MAP20", "RROCK07", "BGFLAT20"),
                30 => ("finale MAP30", "RROCK17", "BGFLAT30"),
                15 => ("finale MAP15", "RROCK13", "BGFLAT15"),
                _ => ("finale MAP31", "RROCK19", "BGFLAT31"),
            }
        } else {
            match self.gameepisode {
                1 => ("finale E1", "FLOOR4_8", "BGFLATE1"),
                2 => ("finale E2", "SFLR6_1", "BGFLATE2"),
                3 => ("finale E3", "MFLR8_4", "BGFLATE3"),
                _ => ("finale E4", "MFLR8_3", "BGFLATE4"),
            }
        };
        let flat = self.info.bgflats.get(bg).cloned().unwrap_or_else(|| flat.to_string());
        let text = self.info.text(key);
        self.change_music(if self.doom2 { "read_m" } else { "victor" }, true);
        self.flow.finale = Some(Finale {
            stage: FinaleStage::Text,
            count: 0,
            text,
            flat,
            cast_num: 0,
            cast_state: 0,
            cast_tics: 0,
            cast_frames: 0,
            cast_death: false,
            cast_onmelee: false,
            cast_attacking: false,
            last_end_n: -1,
        });
        self.flow.wipe = true;
    }

    fn finale_ticker(&mut self) {
        let Some(mut f) = self.flow.finale.take() else { return };
        if self.doom2 && f.count > 50 {
            let any = self.players.iter().any(|p| p.cmd.buttons != 0);
            if any {
                if self.gamemap == 30 {
                    self.start_cast(&mut f);
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        f.count += 1;
        if f.stage == FinaleStage::Cast {
            self.cast_ticker(&mut f);
        }
        if !self.doom2 && f.stage == FinaleStage::Text && f.count > f.text.len() as i32 * 3 + 250 {
            f.count = 0;
            f.stage = FinaleStage::EndPic;
            self.flow.wipe = true;
            if self.gameepisode == 3 {
                self.change_music("bunny", false);
            }
        }
        if f.stage == FinaleStage::EndPic && self.gameepisode == 3 && !self.doom2 {
            if f.count >= 1180 {
                let n = ((f.count - 1180) / 5).min(6);
                if n > f.last_end_n {
                    f.last_end_n = n;
                    self.start_sound(Source::Nowhere, sfx("pistol"));
                }
            }
        }
        self.flow.finale = Some(f);
    }

    fn start_cast(&mut self, f: &mut Finale) {
        f.stage = FinaleStage::Cast;
        f.cast_num = 0;
        let ty = CAST_ORDER[0].1;
        f.cast_state = self.info.mobjinfo[ty].seestate as usize;
        f.cast_tics = self.info.states[f.cast_state].tics;
        f.cast_death = false;
        f.cast_frames = 0;
        f.cast_onmelee = false;
        f.cast_attacking = false;
        self.flow.wipe = true;
        self.change_music("evil", true);
        self.cast_ticker_step(f);
    }

    fn cast_ticker(&mut self, f: &mut Finale) {
        f.cast_tics -= 1;
        if f.cast_tics > 0 {
            return;
        }
        self.cast_ticker_step(f);
    }

    fn cast_ticker_step(&mut self, f: &mut Finale) {
        let st = self.info.states[f.cast_state];
        if st.tics == -1 || st.next == 0 {
            f.cast_num = (f.cast_num + 1) % CAST_ORDER.len();
            f.cast_death = false;
            let ty = CAST_ORDER[f.cast_num].1;
            let ss = self.info.mobjinfo[ty].seesound;
            if ss != 0 {
                self.start_sound(Source::Nowhere, ss as usize);
            }
            f.cast_state = self.info.mobjinfo[ty].seestate as usize;
            f.cast_frames = 0;
        } else {
            if f.cast_state == 154 {
                f.cast_attacking = false;
                f.cast_frames = 0;
                let ty = CAST_ORDER[f.cast_num].1;
                f.cast_state = self.info.mobjinfo[ty].seestate as usize;
            } else {
                f.cast_state = st.next as usize;
                f.cast_frames += 1;
                let snd = match f.cast_state {
                    154 => Some("dshtgn"),
                    185 => Some("pistol"),
                    218 => Some("shotgn"),
                    256 => Some("vilatk"),
                    336 => Some("skeswg"),
                    338 => Some("skepch"),
                    340 => Some("skeatk"),
                    377 | 380 | 383 => Some("firsht"),
                    417 | 418 | 419 => Some("shotgn"),
                    454 => Some("claw"),
                    486 => Some("sgtatk"),
                    505 | 538 | 567 => Some("firsht"),
                    590 => Some("sklatk"),
                    616 | 617 => Some("shotgn"),
                    648 => Some("plasma"),
                    685 | 687 | 689 => Some("rlaunc"),
                    710 => Some("sklatk"),
                    _ => None,
                };
                if let Some(s) = snd {
                    self.start_sound(Source::Nowhere, sfx(s));
                }
            }
            let ty = CAST_ORDER[f.cast_num].1;
            let info = &self.info.mobjinfo[ty];
            if f.cast_frames == 12 && !f.cast_death {
                f.cast_attacking = true;
                let (first, second) = if f.cast_onmelee { (info.meleestate, info.missilestate) } else { (info.missilestate, info.meleestate) };
                f.cast_state = if first != 0 { first as usize } else { second as usize };
                f.cast_onmelee = !f.cast_onmelee;
            }
            if f.cast_attacking && (f.cast_frames == 24 || f.cast_state == info.seestate as usize) {
                f.cast_attacking = false;
                f.cast_frames = 0;
                f.cast_state = info.seestate as usize;
            }
        }
        f.cast_tics = self.info.states[f.cast_state].tics;
        if f.cast_tics == -1 {
            f.cast_tics = 15;
        }
    }

    /// A key during the cast (chapter 10 §6.3).
    pub fn cast_key(&mut self) {
        let Some(mut f) = self.flow.finale.take() else { return };
        if f.stage == FinaleStage::Cast && !f.cast_death {
            f.cast_death = true;
            let ty = CAST_ORDER[f.cast_num].1;
            let info = self.info.mobjinfo[ty].clone();
            f.cast_state = info.deathstate as usize;
            f.cast_tics = self.info.states[f.cast_state].tics;
            f.cast_frames = 0;
            f.cast_attacking = false;
            if info.deathsound != 0 {
                self.start_sound(Source::Nowhere, info.deathsound as usize);
            }
        }
        self.flow.finale = Some(f);
    }

    // ---- §7 the title loop ----
    pub fn start_title(&mut self) {
        self.flow.demosequence = -1;
        self.flow.advancedemo = true;
    }

    fn page_ticker(&mut self) {
        self.flow.pagetic -= 1;
        if self.flow.pagetic < 0 {
            self.flow.advancedemo = true;
        }
    }

    fn do_advance_demo(&mut self, wad: &Wad, _assets: &Assets) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PlayerState::Live;
        self.flow.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let ultimate = self.version >= GameVersion::Ultimate && !self.doom2;
        let steps = if ultimate { 7 } else { 6 };
        self.flow.demosequence = (self.flow.demosequence + 1) % steps;
        let page = |g: &mut Game, name: &str, tics: i32, music: Option<&str>| {
            g.gamestate = GameState::DemoScreen;
            g.flow.pagename = name.to_string();
            g.flow.pagetic = tics;
            if let Some(m) = music {
                g.change_music(m, false);
            }
        };
        match self.flow.demosequence {
            0 => {
                if self.doom2 {
                    page(self, "TITLEPIC", 385, Some("dm2ttl"));
                } else {
                    page(self, "TITLEPIC", 170, Some("intro"));
                }
            }
            1 => self.defer_title_demo(wad, "DEMO1"),
            2 => page(self, "CREDIT", 200, None),
            3 => self.defer_title_demo(wad, "DEMO2"),
            4 => {
                if self.doom2 {
                    page(self, "TITLEPIC", 385, Some("dm2ttl"));
                } else if self.version >= GameVersion::Ultimate {
                    page(self, "CREDIT", 200, None);
                } else {
                    page(self, "HELP2", 200, None);
                }
            }
            5 => self.defer_title_demo(wad, "DEMO3"),
            _ => self.defer_title_demo(wad, "DEMO4"),
        }
    }

    fn defer_title_demo(&mut self, wad: &Wad, name: &str) {
        let Some(lump) = wad.try_lump(name) else { crate::fatal(&format!("W_GetNumForName: {} not found!", name)) };
        if lump.first().copied() != Some(super::demo::DEMO_VERSION) {
            // the variant §9: skipped, the next step follows at the start of the next tic
            self.flow.advancedemo = true;
            return;
        }
        self.demo.pending = Some(lump.to_vec());
        self.demo.pending_name = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    /// Menu "new game" and cheats.
    pub fn defer_new_game(&mut self, skill: i32, episode: i32, map: i32) {
        self.flow.new_game = (skill, episode, map);
        self.gameaction = GameAction::NewGame;
    }

    /// Rivals for this game (§5).
    pub fn compute_rivals(&mut self) {
        let players = self.playeringame.iter().filter(|&&b| b).count() as i32;
        self.num_rivals = if self.nomonsters {
            0
        } else if self.rivals_param >= 0 {
            self.rivals_param.min(7) as usize
        } else if self.netgame {
            (8 - players).max(0) as usize
        } else {
            7
        };
    }
}
