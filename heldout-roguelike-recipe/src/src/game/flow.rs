//! Game flow (chapter 01): tics, starting games and levels, exits, recordings, the title loop.
use super::mobj::{ONCEILINGZ, ONFLOORZ};
use super::types::*;
use super::*;
use crate::data::*;

const PARS: [[i32; 10]; 4] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330,
    420, 300, 180, 120, 30,
];

pub const DEMOMARKER: u8 = 0x80;

/// Statistics given to the intermission (chapter 01 §6.2).
#[derive(Clone, Default)]
pub struct WbStartStruct {
    pub epsd: i32,
    pub didsecret: bool,
    pub last: i32,
    pub next: i32,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
}

#[derive(Clone, Copy, Default)]
pub struct WbPlayer {
    pub in_: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
}

impl Game {
    // ---------- one tic (§3.1) ----------

    /// Runs one tic. `local` is the command made for the local player in this tic.
    pub fn ticker(&mut self, local: TicCmd) {
        if self.advancedemo {
            self.do_advance_demo();
        }
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn {
                self.do_reborn(i);
            }
        }
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::LoadGame | GameAction::SaveGame => self.gameaction = GameAction::Nothing,
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => self.f_start_finale(),
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Screenshot => {
                    self.hu.screenshot_requested = true;
                    let t = self.text("screenshot");
                    self.players[self.consoleplayer].message = Some(t);
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::EndRun(complete) => self.do_end_run(complete),
                GameAction::NextRun => self.do_next_run(),
                GameAction::Nothing => {}
            }
        }
        // commands of this tic (§3.3)
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            if i == self.consoleplayer {
                self.players[i].cmd = local;
            } else if !self.demoplayback {
                self.players[i].cmd = TicCmd::default();
            }
            if self.demoplayback {
                self.read_demo_cmd(i);
            }
            if self.demorecording {
                self.write_demo_cmd(i);
            }
            if !self.playeringame[i] {
                continue;
            }
            let fwd = self.players[i].cmd.forwardmove as i32;
            if fwd > 50 {
                self.players[i].turbo_marked = true;
            }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i && self.players[i].turbo_marked {
                self.players[i].turbo_marked = false;
                let names = ["Green", "Indigo", "Brown", "Red"];
                let key = format!("chat player {}", i);
                let mut color = self.text(&key);
                if color.ends_with(": ") {
                    color.truncate(color.len() - 2);
                } else {
                    color = names[i].to_string();
                }
                let msg = self.text("turbo").replace("%s", &format!("{}: ", color));
                self.players[self.consoleplayer].message = Some(msg);
            }
        }
        // pause and save buttons (§3.4)
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].cmd.buttons & BT_SPECIAL != 0 {
                match self.players[i].cmd.buttons & BT_SPECIALMASK {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        self.sound.music_paused = self.paused;
                    }
                    BTS_SAVEGAME => {
                        // Roguelike §7: a save button does nothing. Without the variant, saving isn't
                        // implemented either (see REPORT.md).
                    }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            GameState::Level => {
                self.p_ticker();
                if self.variant && self.netgame && self.gameaction == GameAction::Nothing {
                    let alive = (0..4).any(|i| self.playeringame[i] && self.players[i].playerstate == PlayerState::Live);
                    if !alive {
                        self.request_end_run(false);
                    }
                }
                self.st_ticker();
                self.am_ticker();
                self.hu_ticker();
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => self.page_ticker(),
            GameState::Summary => self.summary_ticker(),
        }
        self.gametic += 1;
    }

    /// The level itself (P_Ticker).
    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menu.active && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        for i in 0..4 {
            if self.playeringame[i] {
                self.player_think(i);
            }
        }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
    }

    fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(id) => {
                    if !self.mobjs[id as usize].removed {
                        self.mobj_thinker(id);
                    }
                }
                Thinker::Removed => {}
                _ => self.run_mover(i),
            }
            i += 1;
        }
    }

    fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        if self.iquehead == self.iquetail {
            return;
        }
        if self.leveltime - self.itemrespawntime[self.iquetail] < 30 * 35 {
            return;
        }
        let mt = self.itemrespawnque[self.iquetail];
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let ss = self.level.point_in_subsector(x, y);
        let fz = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fz, MT_ITEM_FOG);
        self.start_sound(SoundOrigin::Mobj(mo), SFX_ITMBK);
        let Some(i) = self.defs.mobjinfo.iter().position(|m| m.doomednum == mt.type_ as i32) else {
            crate::fatal(&format!("P_RespawnSpecials: unknown type {}", mt.type_));
        };
        let z = if self.defs.mobjinfo[i].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        let m = &mut self.mobjs[mo as usize];
        m.spawnpoint = mt;
        m.angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.iquetail = (self.iquetail + 1) & 127;
    }

    // ---------- starting games and levels (§4) ----------

    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        if self.paused {
            self.paused = false;
            self.sound.music_paused = false;
        }
        let skill = skill.min(4);
        let mut episode = episode;
        if self.version >= 8 {
            if episode == 0 {
                episode = 4;
            }
        } else {
            episode = episode.clamp(1, 3);
        }
        if self.edition == Edition::Shareware && episode > 1 {
            episode = 1;
        }
        let mut map = map.max(1);
        if !self.commercial() && map > 9 {
            map = 9;
        }
        self.prndindex = 0;
        self.rndindex = 0;
        self.respawnmonsters = skill == 4 || self.respawnparm;
        let prev = self.gameskill;
        if self.fastparm || (skill == 4 && prev != 4) {
            for s in 477..=489 {
                self.defs.states[s].tics >>= 1;
            }
            self.defs.mobjinfo[MT_BARON_SHOT].speed = 20 * FRACUNIT;
            self.defs.mobjinfo[MT_CACODEMON_SHOT].speed = 20 * FRACUNIT;
            self.defs.mobjinfo[MT_IMP_SHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && prev == 4 {
            for s in 477..=489 {
                self.defs.states[s].tics <<= 1;
            }
            self.defs.mobjinfo[MT_BARON_SHOT].speed = 15 * FRACUNIT;
            self.defs.mobjinfo[MT_CACODEMON_SHOT].speed = 10 * FRACUNIT;
            self.defs.mobjinfo[MT_IMP_SHOT].speed = 10 * FRACUNIT;
        }
        for i in 0..4 {
            self.players[i].playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        if self.automapactive {
            // closed without the closing steps (chapter 10 §3.2)
            self.am_stop_new_game();
        }
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        self.choose_sky();
        self.do_load_level();
    }

    pub fn choose_sky(&mut self) {
        let name = if self.commercial() {
            if self.gamemap < 12 {
                "SKY1"
            } else if self.gamemap < 21 {
                "SKY2"
            } else {
                "SKY3"
            }
        } else {
            match self.gameepisode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = self.gfx.texture_num(&crate::wad::name8(name));
    }

    pub fn map_name(&self, episode: i32, map: i32) -> String {
        if self.commercial() {
            format!("MAP{:02}", map)
        } else {
            format!("E{}M{}", episode, map)
        }
    }

    pub fn do_load_level(&mut self) {
        if self.variant {
            // Roguelike §4: the sky is chosen at every level start
            self.choose_sky();
        }
        self.gamestate = GameState::Level;
        self.wipe_requested = true;
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; 4];
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.input.clear();
        self.paused = false;
        self.sound.music_paused = false;
        for p in self.players.iter_mut() {
            p.turbo_marked = false;
        }
        if self.variant {
            self.run.map_reached = (self.gameepisode, self.gamemap);
        }
    }

    /// Chapter 03 §3.
    fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wi.wminfo.maxfrags = 0;
        self.wi.wminfo.partime = 180;
        for i in 0..4 {
            self.players[i].killcount = 0;
            self.players[i].itemcount = 0;
            self.players[i].secretcount = 0;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.s_start();
        self.thinkers.clear();
        for m in self.mobjs.iter_mut() {
            m.removed = true;
        }
        let name = self.map_name(self.gameepisode, self.gamemap);
        self.level = Level::load(&self.wad, &self.gfx, &name);
        self.leveltime = 0;
        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        self.braintargets.clear();
        self.braintargeton = 0;
        // Roguelike §2.1: the run sequence
        if self.variant {
            let l = if self.commercial() { self.gamemap } else { 10 * self.gameepisode + self.gamemap };
            self.run.seq = self.run.seed.wrapping_add(7919u32.wrapping_mul(l as u32));
        }
        for p in self.players.iter_mut() {
            p.mo = NOMOBJ;
        }
        let things = self.level.things.clone();
        let first_mobj = self.mobjs.len();
        for mt in things {
            if !self.commercial() && matches!(mt.type_, 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84) {
                break;
            }
            self.spawn_map_thing(mt);
        }
        if std::env::var_os("DOOMRS_DUMPTHINGS").is_some() {
            for m in &self.mobjs[first_mobj..] {
                let sp = m.spawnpoint;
                println!("thing {} {} {}", sp.type_, sp.x, sp.y);
            }
        }
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.playeringame[i] {
                    self.players[i].mo = NOMOBJ;
                    self.deathmatch_spawn_player(i, true);
                }
            }
        } else {
            for i in 0..4 {
                if self.playeringame[i] && self.players[i].mo == NOMOBJ {
                    crate::fatal(&format!("P_SetupLevel: missing player {} start", i + 1));
                }
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.spawn_specials();
    }

    fn do_new_game(&mut self) {
        self.demoplayback = false;
        self.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        for i in 1..4 {
            self.playeringame[i] = false;
        }
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        self.variant = true;
        let (s, e, m) = (self.run.d_skill, self.run.d_episode, self.run.d_map);
        self.start_run_stats(self.run.d_seed, self.run.d_keep_cheat, e);
        self.gameaction = GameAction::Nothing;
        self.init_new(s, e, m);
        self.run.start_episode = if self.commercial() { 1 } else { self.gameepisode };
    }

    /// A new game becomes the pending change (menu, idclev).
    pub fn defer_init_new(&mut self, skill: i32, episode: i32, map: i32, seed: u32, keep_cheat: bool) {
        self.run.d_skill = skill;
        self.run.d_episode = episode;
        self.run.d_map = map;
        self.run.d_seed = seed;
        self.run.d_keep_cheat = keep_cheat;
        self.gameaction = GameAction::NewGame;
    }

    // ---------- rebirth (§5.1) ----------

    fn do_reborn(&mut self, p: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        let mo = self.players[p].mo;
        if mo != NOMOBJ {
            self.mobjs[mo as usize].player = None;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(p, false);
            return;
        }
        let own = self.playerstarts[p].unwrap_or(MapThing { x: 0, y: 0, angle: 0, type_: (p + 1) as i16, options: 0 });
        if self.check_spot(p, own, false) {
            self.spawn_player(own);
            return;
        }
        for i in 0..4 {
            let mut st = self.playerstarts[i].unwrap_or(MapThing { x: 0, y: 0, angle: 0, type_: (i + 1) as i16, options: 0 });
            if self.check_spot(p, st, false) {
                st.type_ = (p + 1) as i16;
                self.spawn_player(st);
                return;
            }
        }
        self.spawn_player(own);
    }

    fn check_spot(&mut self, p: usize, mt: MapThing, loading: bool) -> bool {
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        if loading {
            for i in 0..p {
                if !self.playeringame[i] {
                    continue;
                }
                let m = self.players[i].mo;
                if m != NOMOBJ && self.mobjs[m as usize].x == x && self.mobjs[m as usize].y == y {
                    return false;
                }
            }
            return true;
        }
        let mo = self.players[p].mo;
        if !self.check_position(mo, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            let old = self.bodyque[self.bodyqueslot % 32];
            self.remove_mobj(old);
        }
        self.bodyque[self.bodyqueslot % 32] = mo;
        self.bodyqueslot += 1;
        const SHIFT: [(i32, i32); 8] = [
            (1310700, 500),
            (926460, 927160),
            (-500, 1310700),
            (-927160, 926460),
            (500, 876761216),
            (1311720, -1309700),
            (500, 500),
            (927160, 1311720),
        ];
        let d = ((mt.angle as i32 / 45).rem_euclid(8)) as usize;
        let ss = self.level.point_in_subsector(x, y);
        let fz = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let fog = self.spawn_mobj(x.wrapping_add(SHIFT[d].0), y.wrapping_add(SHIFT[d].1), fz, MT_TELEPORT_FOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound(SoundOrigin::Mobj(fog), SFX_TELEPT);
        }
        true
    }

    fn deathmatch_spawn_player(&mut self, p: usize, loading: bool) {
        let n = self.deathmatchstarts.len();
        if n < 4 {
            crate::fatal(&format!("Only {} deathmatch spots, 4 required", n));
        }
        for _ in 0..20 {
            let i = (self.p_random() as usize) % n;
            let mut st = self.deathmatchstarts[i];
            if self.check_spot(p, st, loading) {
                st.type_ = (p + 1) as i16;
                self.deathmatchstarts[i].type_ = (p + 1) as i16;
                self.spawn_player(st);
                return;
            }
        }
        match self.playerstarts[p] {
            Some(st) => self.spawn_player(st),
            None => {
                if loading {
                    crate::fatal("no player start for deathmatch");
                }
            }
        }
    }

    // ---------- finishing a level (§6) ----------

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.commercial() && self.wad.check_num("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    fn player_finish_level(&mut self, p: usize) {
        let pl = &mut self.players[p];
        pl.powers = [0; NUMPOWERS];
        pl.cards = [false; 6];
        let mo = pl.mo;
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.damagecount = 0;
        pl.bonuscount = 0;
        if mo != NOMOBJ {
            self.mobjs[mo as usize].flags &= !MF_SHADOWED;
        }
    }

    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        if self.variant {
            self.run_add_level(true);
        }
        for i in 0..4 {
            if self.playeringame[i] {
                self.player_finish_level(i);
            }
        }
        if self.automapactive {
            self.am_stop();
        }
        self.hu.automap_hides_view = true;
        if !self.commercial() {
            match self.gamemap {
                8 => {
                    self.gameaction = GameAction::Victory;
                    return;
                }
                9 => {
                    for p in self.players.iter_mut() {
                        p.didsecret = true;
                    }
                }
                _ => {}
            }
        }
        let mut w = self.wi.wminfo.clone();
        w.didsecret = self.players[self.consoleplayer].didsecret;
        w.epsd = self.gameepisode - 1;
        w.last = self.gamemap - 1;
        if self.commercial() {
            if self.secretexit {
                match self.gamemap {
                    15 => self.wminfo_next = 30,
                    31 => self.wminfo_next = 31,
                    _ => {}
                }
            } else {
                match self.gamemap {
                    31 | 32 => self.wminfo_next = 15,
                    _ => self.wminfo_next = self.gamemap,
                }
            }
        } else if self.secretexit {
            self.wminfo_next = 8;
        } else if self.gamemap == 9 {
            match self.gameepisode {
                1 => self.wminfo_next = 3,
                2 => self.wminfo_next = 5,
                3 => self.wminfo_next = 6,
                4 => self.wminfo_next = 2,
                _ => {}
            }
        } else {
            self.wminfo_next = self.gamemap;
        }
        w.next = self.wminfo_next;
        w.maxkills = self.totalkills;
        w.maxitems = self.totalitems;
        w.maxsecret = self.totalsecret;
        w.partime = if self.commercial() {
            if self.gamemap == 33 {
                -168538955
            } else {
                35 * CPARS.get((self.gamemap - 1) as usize).copied().unwrap_or(0)
            }
        } else if self.gameepisode == 4 {
            35 * CPARS.get(self.gamemap as usize).copied().unwrap_or(0)
        } else {
            35 * PARS[self.gameepisode.clamp(0, 3) as usize][self.gamemap.clamp(0, 9) as usize]
        };
        w.pnum = self.consoleplayer;
        for i in 0..4 {
            let p = &self.players[i];
            w.plyr[i] = WbPlayer {
                in_: self.playeringame[i],
                skills: p.killcount,
                sitems: p.itemcount,
                ssecret: p.secretcount,
                stime: self.leveltime,
                frags: p.frags,
            };
        }
        self.wi.wminfo = w;
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        self.wi_start();
    }

    /// The intermission is over (G_WorldDone).
    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.commercial() {
            match self.gamemap {
                15 | 31 => {
                    if self.secretexit {
                        self.f_start_finale();
                    }
                }
                6 | 11 | 20 | 30 => self.f_start_finale(),
                _ => {}
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo_next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
        self.hu.automap_hides_view = false;
    }

    // ---------- recordings (chapter 12) ----------

    pub fn record_demo(&mut self, name: &str) {
        self.usergame = false;
        self.record_name = if name.to_ascii_lowercase().ends_with(".lmp") { name.to_string() } else { format!("{}.lmp", name) };
        self.demorecording = true;
    }

    pub fn begin_recording(&mut self) {
        let mut d = Vec::new();
        let v150 = self.variant;
        d.push(if v150 { 150 } else { 109 });
        d.push(self.gameskill as u8);
        d.push(self.gameepisode as u8);
        d.push(self.gamemap as u8);
        d.push(self.deathmatch as u8);
        d.push(self.respawnparm as u8);
        d.push(self.fastparm as u8);
        d.push(self.nomonsters as u8);
        d.push(self.consoleplayer as u8);
        for i in 0..4 {
            d.push(self.playeringame[i] as u8);
        }
        if v150 {
            d.extend_from_slice(&self.run.first_seed.to_le_bytes());
        }
        self.demo = Some(Demo { data: d, pos: 0 });
    }

    fn read_demo_cmd(&mut self, p: usize) {
        let Some(demo) = self.demo.as_mut() else { return };
        if demo.pos >= demo.data.len() || demo.data[demo.pos] == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        let d = &demo.data;
        let at = |k: usize| -> u8 { d.get(demo.pos + k).copied().unwrap_or(0) };
        let cmd = &mut self.players[p].cmd;
        cmd.forwardmove = at(0) as i8;
        cmd.sidemove = at(1) as i8;
        cmd.angleturn = ((at(2) as u16) << 8) as i16;
        cmd.buttons = at(3);
        demo.pos += 4;
    }

    fn write_demo_cmd(&mut self, p: usize) {
        if self.input.quit_recording_key() {
            self.check_demo_status();
            return;
        }
        let cmd = self.players[p].cmd;
        let full = self.demo.as_ref().map(|d| d.data.len() + 16 > self.record_max).unwrap_or(false);
        if full || cmd.forwardmove == -128 {
            self.check_demo_status();
            return;
        }
        let Some(demo) = self.demo.as_mut() else { return };
        let turn = ((cmd.angleturn as i32 + 128) >> 8) as u8;
        demo.data.push(cmd.forwardmove as u8);
        demo.data.push(cmd.sidemove as u8);
        demo.data.push(turn);
        demo.data.push(cmd.buttons);
        // make sure the game uses what a playback would read
        self.players[p].cmd.angleturn = ((turn as u16) << 8) as i16;
    }

    pub fn defer_play_demo(&mut self, name: &str) {
        self.demoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let data: Vec<u8> = match self.wad.check_num(&self.demoname) {
            Some(l) => self.wad.lump(l).to_vec(),
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", self.demoname)),
        };
        let mut pos = 0;
        let ver = data.first().copied().unwrap_or(0);
        let (skill, episode, map);
        if self.version == 1 && ver <= 4 {
            skill = ver as i32;
            episode = data.get(1).copied().unwrap_or(1) as i32;
            map = data.get(2).copied().unwrap_or(1) as i32;
            self.deathmatch = 0;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            for i in 0..4 {
                self.playeringame[i] = data.get(3 + i).copied().unwrap_or(0) != 0;
            }
            pos = 7;
            self.variant = false;
        } else {
            if ver != 109 && ver != 150 {
                crate::fatal(&format!(
                    "Demo is from a different game version!\n(read {}, should be {})",
                    ver,
                    if self.version >= 6 { 109 } else { 109 }
                ));
            }
            if data.len() < 13 {
                crate::fatal("demo too short");
            }
            pos += 1;
            skill = data[pos] as i32;
            episode = data[pos + 1] as i32;
            map = data[pos + 2] as i32;
            self.deathmatch = data[pos + 3] as i32;
            self.respawnparm = data[pos + 4] != 0;
            self.fastparm = data[pos + 5] != 0;
            self.nomonsters = data[pos + 6] != 0;
            self.consoleplayer = (data[pos + 7] & 3) as usize;
            for i in 0..4 {
                self.playeringame[i] = data[pos + 8 + i] != 0;
            }
            pos += 12;
            if ver == 150 {
                if data.len() < 17 {
                    crate::fatal("demo too short");
                }
                let seed = u32::from_le_bytes([data[13], data[14], data[15], data[16]]);
                pos += 4;
                self.variant = self.deathmatch == 0;
                self.start_run_stats(seed, false, episode);
                self.run.first_seed = seed;
            } else {
                self.variant = false;
            }
        }
        if self.playeringame[1] || self.solo_net {
            self.netgame = true;
            self.netdemo = true;
        }
        self.init_new(skill, episode, map);
        if self.variant {
            self.run.start_episode = if self.commercial() { 1 } else { self.gameepisode };
        }
        self.usergame = false;
        self.demoplayback = true;
        self.demo = Some(Demo { data, pos });
        self.demo_ended = false;
    }

    /// The end of a playback or recording (§3.3 and §2).
    pub fn check_demo_status(&mut self) {
        if self.timingdemo {
            self.demo_ended = true;
            self.quit_requested = Some(format!("timed {} gametics", self.gametic));
            self.demoplayback = false;
            return;
        }
        if self.demoplayback {
            self.demo_ended = true;
            if self.singledemo {
                self.quit_requested = Some(String::new());
            }
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            for i in 1..4 {
                self.playeringame[i] = false;
            }
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.variant = true;
            if !self.singledemo {
                self.advance_demo();
            }
            return;
        }
        if self.demorecording {
            self.finish_recording();
            self.quit_requested = Some(format!("Demo {} recorded", self.record_name));
        }
    }

    pub fn finish_recording(&mut self) {
        if !self.demorecording {
            return;
        }
        self.demorecording = false;
        if let Some(d) = self.demo.as_mut() {
            d.data.push(DEMOMARKER);
            if let Err(e) = std::fs::write(&self.record_name, &d.data) {
                eprintln!("can't write {}: {}", self.record_name, e);
            }
        }
    }

    // ---------- title loop (§7) ----------

    pub fn advance_demo(&mut self) {
        self.advancedemo = true;
    }

    fn page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 {
            self.advance_demo();
        }
    }

    pub fn do_advance_demo(&mut self) {
        self.players[self.consoleplayer].playerstate = PlayerState::Live;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let steps = if self.version == 8 || self.version == 9 { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % steps;
        match self.demosequence {
            0 => {
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
                if self.commercial() {
                    self.pagetic = 35 * 11;
                    self.s_change_music_name("dm2ttl", false);
                } else {
                    self.pagetic = 170;
                    self.s_change_music_name("intro", false);
                }
            }
            1 => self.defer_play_demo("DEMO1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.pagename = "CREDIT".into();
            }
            3 => self.defer_play_demo("DEMO2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if self.commercial() {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    self.s_change_music_name("dm2ttl", false);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.version >= 8 { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.defer_play_demo("DEMO3"),
            _ => self.defer_play_demo("DEMO4"),
        }
    }

    /// Back to step 1 of the title loop (ending a game from the menu).
    pub fn start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.advance_demo();
    }
}
